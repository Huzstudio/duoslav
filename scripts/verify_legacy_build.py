#!/usr/bin/env python3
"""Regenerate legacy learning JSON in a disposable copy; never write into .assets."""
import json
import pathlib
import shutil
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / ".assets/lingo-legacy"


def main():
    with tempfile.TemporaryDirectory(prefix="duoslav-source-parity-") as name:
        target = pathlib.Path(name)
        for folder in ["scripts", "content/ru", "src/data/units"]:
            (target / folder).mkdir(parents=True, exist_ok=True)
        # Explicit educational/script allowlist: no environment, database or backup copies.
        selected = [*SOURCE.glob("content/*.txt"), *SOURCE.glob("content/ru/*.tsv")]
        selected.extend(
            SOURCE / path
            for path in [
                "content/ids.json",
                "content/levels.json",
                "content/legacy-answers.json",
                "src/data/course.json",
                "scripts/build-curriculum.mjs",
                "scripts/russian.mjs",
            ]
        )
        for source in selected:
            shutil.copyfile(source, target / source.relative_to(SOURCE))
        subprocess.run(
            ["node", str(target / "scripts/build-curriculum.mjs")],
            capture_output=True,
            text=True,
            check=True,
        )
        files = ["src/data/curriculum.json"] + [
            str(path.relative_to(SOURCE))
            for path in sorted((SOURCE / "src/data/units").glob("*.json"))
        ]
        mismatches = [
            path
            for path in files
            if json.loads((SOURCE / path).read_text())
            != json.loads((target / path).read_text())
        ]
        if mismatches:
            raise SystemExit("Source/generated mismatch: " + ", ".join(mismatches))
        print(
            f"PASS: isolated regeneration matches curriculum and {len(files) - 1} "
            "localized unit files, including questions and all teaching metadata"
        )


if __name__ == "__main__":
    main()
