#!/usr/bin/env python3
"""Read-only legacy conversion. Never reads databases, environment files or backups."""

import argparse, collections, hashlib, json, pathlib, re, zipfile, xml.etree.ElementTree as ET

ROOT = pathlib.Path(__file__).resolve().parents[1]
TYPES = {
    "fill",
    "mc",
    "meaning",
    "fix",
    "tr",
    "order",
    "ask",
    "reply",
    "transform",
    "dict",
    "write",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encode(data):
    return json.dumps(
        data, ensure_ascii=False, sort_keys=True, separators=(",", ":")
    ).encode()


def convert(source):
    legacy = source / "lingo-legacy"

    def load(p):
        return json.loads((legacy / p).read_text())

    course_raw = load("src/data/course.json")
    course = course_raw["units"]
    cur = load("src/data/curriculum.json")
    ids = load("content/ids.json")
    extra = load("content/legacy-answers.json")
    assert len(set(ids.values())) == len(ids)
    units = {str(i): u for i, u in enumerate(course)}
    ru = {}
    for level in cur["levels"]:
        chunk = level["chunk"]
        units.update(load(f"src/data/units/{chunk}.json"))
        ru.update(load(f"src/data/units/{chunk}.ru.json"))
    assert len(cur["order"]) == len(set(cur["order"])) == len(units)
    authored = {}
    old = []
    current = None
    source_modules = []
    for f in sorted((legacy / "content").glob("*.txt")):
        for line_no, line in enumerate(f.read_text().splitlines(), 1):
            if line.startswith("@module "):
                a = line[8:].split(" | ")
                source_modules.append(
                    {"id": a[0], "level": a[1], "title": a[2], "units": []}
                )
            elif line.startswith("@old "):
                old.append(int(line[5:]))
                source_modules[-1]["units"].append(int(line[5:]))
                current = None
            elif line.startswith("@unit "):
                slug = line[6:].split(" | ")[0]
                current = ids[slug]
                assert current not in authored
                authored[current] = {
                    "path": str(f.relative_to(source)),
                    "line": line_no,
                    "q": [],
                }
                source_modules[-1]["units"].append(current)
            elif re.match(r"^[a-z]+ \| ", line):
                a = line.split(" | ")
                typ = a[0]
                assert typ in TYPES, (f, line_no, typ)
                authored[current]["q"].append((a, line_no))
    assert sorted(old) == list(range(len(course)))
    assert set(authored) == set(ids.values())
    for a, b in zip(source_modules, cur["modules"]):
        for k in ["id", "level", "title", "units"]:
            assert a[k] == b[k], (a["id"], k)
    assert len(source_modules) == len(cur["modules"])
    lessons = []
    counts = collections.defaultdict(collections.Counter)
    mapping = {}
    gaps = []
    dictionary = load("src/data/course-ru-dictionary.json")

    def ru_value(value):
        if isinstance(value, str):
            return dictionary.get(value, value)
        if isinstance(value, list):
            return [ru_value(v) for v in value]
        if isinstance(value, dict):
            return {k: ru_value(v) for k, v in value.items()}
        return value

    def ru_prompt(prompt):
        command = re.match(
            r"^(Seç[^:]*|Düzelt|Virgülü doğru koy):\s*(.*)$", prompt, re.I
        )
        body = command[2] if command else prompt
        if re.search("[çğıİöşüÇĞÖŞÜ]", re.sub(r"\([^)]*\)", "", body)):
            return re.sub(
                r"^Исправлено:",
                "Исправь:",
                re.sub(
                    r"^Seç[^:]*:", "Выбери:", dictionary.get(prompt, prompt), flags=re.I
                ),
            )
        body = re.sub(
            r"\(([^)]*)\)", lambda m: "(" + dictionary.get(m[1], m[1]) + ")", body
        )
        if not command:
            return body
        return (
            (
                "Исправь"
                if command[1].startswith("Düzelt")
                else "Расставь запятые" if command[1].startswith("Virgül") else "Выбери"
            )
            + ": "
            + body
        )

    for n in cur["order"]:
        u = units[str(n)]
        meta = cur["meta"][str(n)]
        questions = []
        if n >= len(course):
            assert ids[u["slug"]] == n
            assert len(authored[n]["q"]) == len(u["q"])
        for i, q in enumerate(u["q"]):
            qid = f"{n}-{i}"
            if isinstance(q, list):
                options = q[2] if isinstance(q[2], list) else []
                typ = (
                    "mc" if options else "fix" if q[0].startswith("Düzelt") else "fill"
                )
                prompt = q[0]
                answer = q[1]
                explanation = (q[4] if len(q) > 4 else "") if options else q[3]
                words = []
                if qid in extra:
                    answer += " / " + extra[qid]
                translation = {
                    "prompt": ru_prompt(prompt),
                    "explanation": dictionary.get(explanation),
                }
            else:
                typ = q["t"]
                prompt = q.get("p", "")
                answer = q["a"]
                explanation = q["e"]
                options = q.get("o", [])
                words = q.get("w", [])
                a, line = authored[n]["q"][i]
                assert a[0] == typ
                assert a[1 if typ == "dict" else 2].strip() == answer
                assert a[-1].strip() == explanation
                if typ != "dict":
                    assert a[1].strip() == prompt
                if typ in {"mc", "meaning"}:
                    assert sorted(options) == sorted(
                        [answer.split(" / ")[0]]
                        + [v.strip() for v in a[3].split(";") if v.strip()]
                    )
                r = ru[str(n)]["q"][i]
                translation = {
                    "prompt": r.get("p", ""),
                    "explanation": r.get("e", ""),
                    "raw": r,
                }
            assert typ in TYPES and answer.strip() and explanation.strip(), qid
            # Explicit spelling tasks retain punctuation distinctions; editorial review can refine this metadata.
            strict = bool(
                re.search(
                    r"apostrof|kesme işareti|iyelik.*kısalt|possessive.*contraction|British English|American English|Amerikan İngilizcesi|İngiliz İngilizcesi",
                    prompt,
                    re.I,
                )
                or re.search(r"kısaltma (?:yok|kullanılmaz)", explanation, re.I)
            )
            availability = (
                "requires_review"
                if typ == "write"
                else "requires_media" if typ == "dict" else "ready"
            )
            questions.append(
                {
                    "id": qid,
                    "type": typ,
                    "prompt": prompt,
                    "answers": answer.split(" / "),
                    "explanation": explanation,
                    "options": options,
                    "words": words,
                    "strict_spelling": strict,
                    "availability": availability,
                    "ru": translation,
                }
            )
            counts[meta["l"]][typ] += 1
            counts[meta["l"]]["alternatives"] += len(answer.split(" / ")) - 1
            if not translation.get("explanation"):
                gaps.append(qid)
        assert len(questions) == meta["n"]
        location = authored.get(
            n, {"path": "lingo-legacy/src/data/course.json", "line": None}
        )
        l = {
            "id": str(n),
            "legacy_id": n,
            "level": meta["l"],
            "title": u["title"],
            "recall": u["recall"],
            "explanation": u.get("rule", ""),
            "questions": questions,
            "source": {"path": location["path"], "line": location["line"]},
            "material": {k: v for k, v in u.items() if k != "q"},
            "ru_material": (
                ru.get(str(n))
                if n >= len(course)
                else ru_value({k: v for k, v in u.items() if k != "q"})
            ),
            "translation_status": "unreviewed",
        }
        l["content_version"] = "sha256:" + sha(encode(l))
        lessons.append(l)
        mapping[str(n)] = {
            "lesson_id": str(n),
            "slug": u.get("slug"),
            "questions": [q["id"] for q in questions],
        }
        counts[meta["l"]]["lessons"] += 1
        counts[meta["l"]]["questions"] += len(questions)
        counts[meta["l"]]["vocabulary"] += len(u.get("vocab", []))
        counts[meta["l"]]["dialogue_lines"] += len(u.get("real", []))
        counts[meta["l"]]["examples"] += len(u.get("ex", []))
    inventory = []
    excluded = collections.Counter()
    media = []
    for p in sorted(source.rglob("*")):
        if not p.is_file():
            continue
        rel = p.relative_to(source)
        parts = rel.parts
        if (
            any(
                x in parts
                for x in [
                    "node_modules",
                    ".git",
                    ".next",
                    "target",
                    "backups",
                    ".claude",
                ]
            )
            or p.name.startswith(".env")
            or p.suffix.lower()
            in {".db", ".sqlite", ".sqlite3", ".bak", ".pem", ".key"}
            or "backup" in p.name.lower()
            or "yedek" in p.name.lower()
        ):
            excluded["private_or_generated_dependency"] += 1
            continue
        suffix = p.suffix.lower()
        category = "application_reference"
        if "content" in parts:
            category = "educational_source"
        if "src/data/" in str(rel):
            category = (
                "generated_copy" if p.name != "course.json" else "educational_source"
            )
        if suffix in {".mp3", ".wav", ".ogg", ".png", ".jpg", ".svg", ".webp", ".docx"}:
            category = "educational_material_candidate"
        if "licenses" in parts or p.name in {"THIRD_PARTY_NOTICES.md", "OFL.txt"}:
            category = "license_notice"
        data = p.read_bytes()
        row = {
            "path": str(rel),
            "file_type": suffix.lstrip(".") or "extensionless",
            "size": len(data),
            "sha256": sha(data),
            "category": category,
        }
        inventory.append(row)
        if suffix in {".mp3", ".wav", ".ogg"}:
            media.append(
                {
                    **row,
                    "mime_type": {
                        ".mp3": "audio/mpeg",
                        ".wav": "audio/wav",
                        ".ogg": "audio/ogg",
                    }[suffix],
                    "object_key": "legacy/" + sha(data) + suffix,
                    "transcript_status": "unreviewed",
                    "upload_status": "pending",
                }
            )
    grammar = source / "Грамматика.docx"
    paragraphs = []
    if grammar.exists():
        with zipfile.ZipFile(grammar) as z:
            xml = ET.fromstring(z.read("word/document.xml"))
            ns = {"w": "http://schemas.openxmlformats.org/wordprocessingml/2006/main"}
            paragraphs = ["".join(t.itertext()) for t in xml.findall(".//w:t", ns)]
    return {
        "levels": [{"id": l["id"], "name": l["name"]} for l in cur["levels"]],
        "modules": cur["modules"],
        "lessons": lessons,
    }, {
        "inventory": inventory,
        "exclusions": dict(excluded),
        "mapping": mapping,
        "media": media,
        "counts": dict(counts),
        "missing_russian_explanation_ids": gaps,
        "russian_prompt_residue_ids": [
            q["id"]
            for l in lessons
            for q in l["questions"]
            if re.search("[çğıİöşüÇĞÖŞÜ]", q["ru"].get("prompt", ""))
        ],
        "grammar_text_fragments": paragraphs,
        "activity_availability": dict(
            collections.Counter(
                q["availability"] for l in lessons for q in l["questions"]
            )
        ),
        "license_notice_paths": [
            r["path"] for r in inventory if r["category"] == "license_notice"
        ],
        "legacy_lesson_count": len(course),
        "authored_lesson_count": len(authored),
        "source_question_parity": "passed",
        "supplemental": {
            k: v for k, v in course_raw.items() if k not in {"units", "studyPlan"}
        },
        "legacy_static_plan_excluded": "studyPlan contains dated learner-specific scheduling; not imported into new accounts",
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", type=pathlib.Path, default=ROOT / ".assets")
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()
    content, report = convert(args.source)
    total = sum(len(l["questions"]) for l in content["lessons"])
    print(
        json.dumps(
            {
                "lessons": len(content["lessons"]),
                "questions": total,
                "parity": report["source_question_parity"],
                "mode": "write" if args.write else "dry-run",
            }
        )
    )
    if not args.write:
        return
    out = ROOT / "backend/content"
    out.mkdir(parents=True, exist_ok=True)
    (out / "curriculum.json").write_bytes(encode(content) + b"\n")
    for name, data in [
        ("source-manifest", report["inventory"]),
        ("identifier-map", report["mapping"]),
        ("media-manifest", report["media"]),
        ("supplemental", report["supplemental"]),
        (
            "coverage",
            {
                k: v
                for k, v in report.items()
                if k not in {"inventory", "mapping", "media", "supplemental"}
            },
        ),
    ]:
        (out / (name + ".json")).write_bytes(encode(data) + b"\n")
    lines = [
        "# Content Migration Report",
        "",
        "Generated by `python3 scripts/migrate_content.py --write`. Sources are read-only. All content remains unreviewed; migration parity does not establish editorial approval.",
        "",
        "| Level | Lessons | Questions | Alternatives beyond canonical | Vocabulary | Dialogue lines |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for l in content["levels"]:
        c = report["counts"][l["id"]]
        lines.append(
            f"| {l['name']} | {c['lessons']} | {c['questions']} | {c['alternatives']} | {c['vocabulary']} | {c['dialogue_lines']} |"
        )
    lines += [
        "",
        f"Total: {len(content['lessons'])} lessons, {total} questions. Frozen course: {report['legacy_lesson_count']} lessons; authored text: {report['authored_lesson_count']} lessons. Generated JSON copies are cross-checked, never counted as separate lessons.",
        "",
        f"Question types: {', '.join(sorted(TYPES))}. Source question type, prompt, answer, explanation, choice sets, lesson membership and question counts cross-check successfully. Raw lesson fields, Russian generated copies and legacy answer overlays are retained. Legacy dictionary is consulted for Russian explanations; {len(report['missing_russian_explanation_ids'])} explanations have no dictionary entry. Present translations still require human review.",
        "",
        f"Russian prompt residue flags: {len(report['russian_prompt_residue_ids'])} prompts contain Turkish-specific characters after localization and require review; this is a review heuristic, not proof that other translations are correct. Russian sessions pin localized answer keys as well as prompts/options.",
        "",
        "Stable lesson IDs retain legacy decimal strings; question IDs retain `lesson-index`. Source slugs are mapped without renaming. Content versions are SHA-256 hashes of normalized imported records. No legacy user progress is read or imported. Legacy browser XP was 10 for first correct, 2 for repeated correct; reviews doubled intervals up to 60 days. New reward rules must be transactional and documented. Personal answer overrides are not global answer keys.",
        "",
        f"Media candidates: {len(report['media'])}; checksums and deterministic R2 keys are local only. MP3 transcripts, grammar topic mapping and audio-to-lesson relationships remain pending human/audio review. DOCX XML text extraction yielded {len(report['grammar_text_fragments'])} fragments preserved in coverage.json; no topic mapping or expert review is claimed.",
        "",
        f"Supplemental legacy content: {len(report['supplemental']['dialogues'])} branching dialogues and {len(report['supplemental']['irregularVerbs'])} irregular verb entries retained in supplemental.json. Dated studyPlan is excluded as learner-specific scheduling; no personal progress is imported. Supplemental learner APIs remain pending.",
        "",
        f"Assessment availability: {report['activity_availability']['ready']} ready, {report['activity_availability']['requires_media']} require verified media, {report['activity_availability']['requires_review']} require writing review. Retaining content does not make blocked activities usable.",
        "",
        "C2: no source level or lessons found; remains an expansion target. Writing requires review and dictation requires verified media; neither receives fabricated automatic scoring.",
        "",
        f"Preserved licensing records: {', '.join(report['license_notice_paths'])}. Original files remain read-only. The lmscn note reports no standalone root license at retrieval; no additional distribution clearance is inferred.",
        "",
        "The source manifest excludes secrets, databases, backups and dependency/build trees before reading bytes. Excluded paths are not published. Existing source licenses/notices remain untouched; distribution/license review is pending.",
        "",
        "## Commands",
        "",
        "```sh",
        "python3 scripts/migrate_content.py          # dry-run and parity validation",
        "python3 scripts/migrate_content.py --write  # deterministic local artifacts",
        "python3 -m unittest discover -s scripts/tests -v",
        "```",
        "",
    ]
    (ROOT / "docs/CONTENT_REPORT.md").write_text("\n".join(lines))


if __name__ == "__main__":
    main()
