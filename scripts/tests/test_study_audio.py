import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import wave

spec = importlib.util.spec_from_file_location("study_audio", Path(__file__).resolve().parents[1] / "build_study_audio.py")
audio = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audio)


class StudyAudioTests(unittest.TestCase):
    def test_cached_slow_speech_must_actually_be_longer(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            asset = {}
            def clip(speed, frames):
                path = root / f"{speed}.wav"
                with wave.open(str(path), "wb") as stream:
                    stream.setparams((1, 2, 22050, 0, "NONE", "NONE"))
                    stream.writeframes(b"\x01\x00" * frames)
                asset[speed] = {"file": path.name, **audio.valid_wav(path)}
            clip("normal", 2205)
            clip("slow", 2205)
            with self.assertRaisesRegex(ValueError, "slow speech"):
                audio.valid_pair(root, asset)
            clip("slow", 4410)
            self.assertGreater(audio.valid_pair(root, asset)["slow"]["duration_seconds"], 0.1)

    def test_jobs_never_invent_missing_translation_and_deduplicate_by_language(self):
        item = {"id": "l:example:0", "en": "Hello", "source_sha256": "source", "kind": "example", "translations": {"tr": {"text": " Merhaba  dünya ", "status": "unreviewed"}, "ru": {"text": None, "status": "missing"}}}
        source = {"lessons": [{"id": "l", "items": [item, item]}]}
        jobs = audio.jobs(source)
        self.assertEqual(len(jobs), 1)
        self.assertEqual(next(iter(jobs.values()))["text"], "Merhaba dünya")
        self.assertNotEqual(audio.audio_key("tr", "test"), audio.audio_key("ru", "test"))
        report = audio.coverage(source)
        self.assertEqual(report["coverage"]["ru"]["example"]["missing"], 2)
        self.assertEqual(report["missing"][0]["source_sha256"], "source")

    def test_wav_checksums_and_atomic_manifest_survive_partial_generation(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            path = root / "clip.wav"
            with wave.open(str(path), "wb") as stream:
                stream.setparams((1, 2, 22050, 0, "NONE", "NONE"))
                stream.writeframes(b"\x01\x00" * 2205)
            info = audio.valid_wav(path)
            self.assertEqual(info["duration_seconds"], 0.1)
            self.assertEqual(audio.valid_wav(path, info["sha256"]), info)
            with self.assertRaises(ValueError):
                audio.valid_wav(path, "wrong")
            audio.atomic(root / "manifest.json", json.dumps({"assets": {}}).encode())
            self.assertEqual(json.loads((root / "manifest.json").read_text()), {"assets": {}})
            self.assertEqual(sorted(p.name for p in root.iterdir()), ["clip.wav", "manifest.json"])
