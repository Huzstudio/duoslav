#!/usr/bin/env python3
"""Build a resumable, checksummed Piper audio pack from the Rust teaching export.

uv run --with piper-tts==1.8.0 python scripts/build_study_audio.py --source export.json
No database, learner data, credentials, runtime inference service or source writes.
"""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import tempfile
import urllib.request
import wave

VOICES = {"tr": "tr_TR-dfki-medium", "ru": "ru_RU-denis-medium"}
PATHS = {"tr": "tr/tr_TR/dfki/medium", "ru": "ru/ru_RU/denis/medium"}
BASE = "https://huggingface.co/rhasspy/piper-voices/resolve/"


def normalize(text):
    return " ".join(text.split())


def digest(data):
    return hashlib.sha256(data).hexdigest()


def audio_key(language, text):
    return digest(f"{language}\n{normalize(text)}".encode())


def atomic(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        temporary = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        except BaseException:
            temporary.unlink(missing_ok=True)
            raise
    os.replace(temporary, path)


def valid_wav(path, expected=None):
    data = path.read_bytes()
    if expected and digest(data) != expected:
        raise ValueError(f"checksum mismatch: {path.name}")
    with wave.open(str(path)) as stream:
        if stream.getnchannels() != 1 or stream.getsampwidth() != 2 or stream.getnframes() == 0:
            raise ValueError(f"invalid PCM audio: {path.name}")
        frames = stream.readframes(stream.getnframes())
        if not any(frames):
            raise ValueError(f"silent audio: {path.name}")
        return {"sha256": digest(data), "sample_rate": stream.getframerate(), "duration_seconds": round(stream.getnframes() / stream.getframerate(), 3)}


def valid_pair(root, asset):
    clips = {speed: valid_wav(root / asset[speed]["file"], asset[speed]["sha256"]) for speed in ["normal", "slow"]}
    if clips["slow"]["duration_seconds"] <= clips["normal"]["duration_seconds"]:
        raise ValueError("slow speech must be longer than normal speech")
    return clips


def jobs(source, kinds=None):
    """Only explicitly present translations, deduplicated by language and normalized text."""
    out = {}
    for lesson in [*source["lessons"], {"items": source.get("supplemental_items", [])}]:
        for item in lesson["items"]:
            if kinds and item["kind"] not in kinds:
                continue
            for language in VOICES:
                translation = item["translations"][language]
                text = translation["text"]
                if text and translation["status"] != "missing":
                    text = normalize(text)
                    job = {"language": language, "text": text, "voice": VOICES[language]}
                    if item["kind"] == "dialogue":
                        # Speaker labels belong in the transcript, not in the actor's spoken line.
                        body = re.sub(r"^[^:\n]{1,40}:\s*", "", text)
                        if body != text:
                            job["spoken_text"] = body
                    out.setdefault(audio_key(language, text), job)
    return out


def coverage(source):
    out = {language: {} for language in VOICES}
    missing = []
    for lesson in [*source["lessons"], {"items": source.get("supplemental_items", [])}]:
        for item in lesson["items"]:
            for language in VOICES:
                counts = out[language].setdefault(item["kind"], {"present": 0, "missing": 0})
                found = bool(item["translations"][language]["text"])
                counts["present" if found else "missing"] += 1
                if not found:
                    missing.append({"id": item["id"], "source_sha256": item["source_sha256"], "en": item["en"], "language": language})
    return {"lessons": len(source["lessons"]), "coverage": out, "missing": missing}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=Path("generated/study-audio"))
    parser.add_argument("--models", type=Path, default=Path("generated/piper-models"))
    parser.add_argument("--report-only", action="store_true")
    parser.add_argument("--limit", type=int)
    parser.add_argument("--language", choices=list(VOICES))
    parser.add_argument("--threads", type=int, default=2, choices=range(1, 9), metavar="1..8", help="ONNX intra-op threads; keep 2 beside interactive development")
    args = parser.parse_args()
    source = json.loads(args.source.read_text())
    if source.get("version") != 1:
        parser.error("unsupported teaching export version")
    report = coverage(source)
    atomic(args.output / "coverage.json", json.dumps(report, ensure_ascii=False, indent=2).encode())
    selected = jobs(source)
    if args.language:
        selected = {k: v for k, v in selected.items() if v["language"] == args.language}
    if args.limit is not None:
        if args.limit < 1:
            parser.error("--limit must be positive")
        selected = dict(list(selected.items())[:args.limit])
    print(json.dumps({"lessons": report["lessons"], "unique_translations": len(jobs(source)), "selected": len(selected), "coverage": report["coverage"]}), flush=True)
    if args.report_only:
        return

    from piper import PiperVoice, SynthesisConfig
    import onnxruntime
    from importlib.metadata import version
    if version("piper-tts") != "1.8.0":
        raise RuntimeError("Use piper-tts==1.8.0 for a reproducible synthesis recipe")

    # Bound CPU usage so generation can run beside local development.
    sessions = {}
    recipe = {"piper_version": "1.8.0", "length_scales": {"normal": 1.0, "slow": 1.35}}
    manifest_path = args.output / "manifest.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {"version": 1, "assets": {}}
    if manifest.get("version") != 1:
        raise ValueError("unsupported existing audio manifest")
    for index, (key, job) in enumerate(selected.items(), 1):
        lang = job["language"]
        model_dir = args.models / lang
        model_dir.mkdir(parents=True, exist_ok=True)
        revision_path = model_dir / "revision.txt"
        if not revision_path.exists():
            with urllib.request.urlopen("https://huggingface.co/api/models/rhasspy/piper-voices", timeout=60) as response:
                revision = json.load(response)["sha"]
            atomic(revision_path, revision.encode())
        revision = revision_path.read_text().strip()
        if len(revision) != 40 or any(c not in "0123456789abcdef" for c in revision):
            raise ValueError("invalid pinned model revision")
        for filename in [job["voice"] + ".onnx", job["voice"] + ".onnx.json", "MODEL_CARD"]:
            destination = model_dir / filename
            if not destination.exists():
                url = f"{BASE}{revision}/{PATHS[lang]}/{filename}"
                with urllib.request.urlopen(url, timeout=120) as response:
                    atomic(destination, response.read())
        model_path = model_dir / (job["voice"] + ".onnx")
        if lang not in sessions:
            options = onnxruntime.SessionOptions()
            options.intra_op_num_threads = args.threads
            options.inter_op_num_threads = 1
            voice = PiperVoice.load(str(model_path))
            voice.session = onnxruntime.InferenceSession(str(model_path), sess_options=options, providers=["CPUExecutionProvider"])
            sessions[lang] = (voice, digest(model_path.read_bytes()))
        voice, model_hash = sessions[lang]
        asset = {**job, "recipe": {**recipe, "model_sha256": model_hash, "revision": revision}}
        if "spoken_text" in job:
            asset["recipe"]["text_preparation"] = "dialogue_body_v1"
        old = manifest["assets"].get(key)
        if old and old.get("recipe") == asset["recipe"]:
            try:
                valid_pair(args.output, old)
                continue
            except (OSError, ValueError, wave.Error):
                pass
        for speed, length_scale in recipe["length_scales"].items():
            filename = f"{key}-{speed}.wav"
            with tempfile.NamedTemporaryFile(dir=args.output, suffix=".wav", delete=False) as f:
                temporary = Path(f.name)
            try:
                # Piper's sampled phoneme durations can make a very short slow
                # utterance shorter by chance. Retry the same synthesis recipe;
                # never publish or resume a pair that contradicts its controls.
                for attempt in range(5):
                    with wave.open(str(temporary), "wb") as output:
                        voice.synthesize_wav(job.get("spoken_text", job["text"]), output, syn_config=SynthesisConfig(length_scale=length_scale))
                    info = valid_wav(temporary)
                    if speed != "slow" or info["duration_seconds"] > asset["normal"]["duration_seconds"]:
                        break
                else:
                    raise ValueError(f"slow synthesis remained too short after five attempts: {key}")
                os.replace(temporary, args.output / filename)
            finally:
                temporary.unlink(missing_ok=True)
            asset[speed] = {"file": filename, **info}
        manifest["assets"][key] = asset
        if index % 25 == 0 or index == len(selected):
            atomic(manifest_path, json.dumps(manifest, ensure_ascii=False, indent=2).encode())
            print(json.dumps({"processed": index, "selected": len(selected), "language": lang}), flush=True)
    atomic(manifest_path, json.dumps(manifest, ensure_ascii=False, indent=2).encode())
    notice = """# Study audio notices

Generated with Piper 1.8.0 (GPL-3.0): https://github.com/OHF-Voice/piper1-gpl
Models: https://huggingface.co/rhasspy/piper-voices — see the pinned revisions and model hashes in manifest.json.
Turkish tr_TR-dfki-medium: DFKI OpenTTS dataset, CC BY-NC-SA 4.0, https://github.com/marytts/dfki-ot-data/ . Personal/non-commercial use only.
Russian ru_RU-denis-medium: OHF Voice dataset, CC0, https://github.com/OHF-Voice/voice-datasets .
The model cards describe fine-tuning from the Lessac voice; retain upstream notices. The repository-wide MIT label does not replace per-voice terms.
Translations and generated pronunciations are unreviewed drafts, not human-approved teaching audio.
Missing translations were drafted locally with facebook/nllb-200-distilled-1.3B (CC BY-NC 4.0), with source-bound editorial corrections; see the repository's study-translations.json translation_generation metadata for the pinned model revision. https://huggingface.co/facebook/nllb-200-distilled-1.3B
"""
    atomic(args.output / "NOTICE.md", notice.encode())
    print(json.dumps({"complete": True, "assets": len(manifest["assets"])}), flush=True)


if __name__ == "__main__":
    main()
