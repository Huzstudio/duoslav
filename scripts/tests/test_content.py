import importlib.util, pathlib, unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "migration", ROOT / "scripts/migrate_content.py"
)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class MigrationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.content, cls.report = m.convert(ROOT / ".assets")

    def test_repeatable_conversion(self):
        content, report = m.convert(ROOT / ".assets")
        self.assertEqual(m.encode(content), m.encode(self.content))
        self.assertEqual(m.encode(report), m.encode(self.report))

    def test_parity_and_unique_ids(self):
        lessons = self.content["lessons"]
        self.assertEqual(len(lessons), 254)
        questions = [q for l in lessons for q in l["questions"]]
        self.assertEqual(len(questions), 3985)
        self.assertEqual(len({q["id"] for q in questions}), 3985)

    def test_supplemental_content(self):
        self.assertEqual(len(self.report["supplemental"]["dialogues"]), 14)
        self.assertEqual(len(self.report["supplemental"]["irregularVerbs"]), 69)
        self.assertNotIn("studyPlan", self.report["supplemental"])

    def test_no_personal_data_in_manifest(self):
        for row in self.report["inventory"]:
            self.assertNotIn(".env", row["path"])
            self.assertNotIn("node_modules", row["path"])
            self.assertNotIn("backup", row["path"].lower())

    def test_answer_overlay_and_unavailable_scoring(self):
        qs = {q["id"]: q for l in self.content["lessons"] for q in l["questions"]}
        self.assertIn("The woman that called you is my aunt.", qs["82-5"]["answers"])
        for q in qs.values():
            if q["type"] in {"write", "dict"}:
                self.assertNotEqual(q["availability"], "ready")


if __name__ == "__main__":
    unittest.main()
