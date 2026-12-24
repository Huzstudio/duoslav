import sys
from pathlib import Path
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import translate_study_missing as translate
import build_study_audio as audio


class TeachingTranslationTests(unittest.TestCase):
    def test_dialogue_roles_are_separate_from_the_translated_utterance(self):
        body, role = translate.body_and_role({"kind": "dialogue", "en": "Receptionist: Can I help you?"})
        self.assertEqual(body, "Can I help you?")
        self.assertEqual(translate.local_role(role, "tr"), "Resepsiyon görevlisi")
        self.assertEqual(translate.local_role(role, "ru"), "Администратор")
        self.assertEqual(translate.local_role("Amina", "ru"), "Amina")

    def test_segmentation_never_loses_words_or_truncates_the_source(self):
        class Tokenizer:
            def encode(self, text):
                return text.split()
        text = "Mr. Brown reads the report. He asks a question. " * 12
        pieces = translate.split_input(text.strip(), Tokenizer(), budget=15)
        self.assertEqual(" ".join(pieces), text.strip())
        self.assertTrue(all(len(p.split()) <= 15 for p in pieces))
        self.assertEqual(translate.split_input("At nine. The lesson starts at ten.", Tokenizer()), ["At nine.", "The lesson starts at ten."])
        self.assertEqual(translate.split_input("She said, 'Hello.' I waved… Then left.", Tokenizer()), ["She said, 'Hello.'", "I waved…", "Then left."])

    def test_qa_catches_changed_numbers_negation_and_important_lexical_meaning(self):
        self.assertIn("numerals", translate.quality_issues("There are 26 letters.", "Есть 25 букв.", "ru"))
        self.assertIn("negative_meaning", translate.quality_issues("They did not agree.", "Они согласились.", "ru"))
        self.assertIn("meaning_surname", translate.quality_issues("My surname is Kaya.", "Меня зовут Кая.", "ru"))
        self.assertIn("meaning_spell", translate.quality_issues("Can you spell it?", "Вы можете это произнести?", "ru"))
        self.assertNotIn("meaning_spell", translate.quality_issues("Can you spell it?", "Можете сказать это по буквам?", "ru"))

    def test_speaker_labels_are_retained_in_identity_but_not_spoken(self):
        item = {"kind": "dialogue", "translations": {"tr": {"text": "A: Merhaba.", "status": "unreviewed"}, "ru": {"text": "B: Привет.", "status": "unreviewed"}}}
        jobs = audio.jobs({"lessons": [{"items": [item]}]})
        tr = jobs[audio.audio_key("tr", "A: Merhaba.")]
        self.assertEqual(tr["text"], "A: Merhaba.")
        self.assertEqual(tr["spoken_text"], "Merhaba.")
