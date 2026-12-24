#!/usr/bin/env python3
"""Propose source-bound missing TR/RU teaching translations with pinned local NLLB.

Produces a reviewable overlay and QA report; never edits lesson sources or marks expert approval.
Inference is local; only public model files are downloaded by --prepare-model.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re

from build_study_audio import atomic, normalize

MODEL = "facebook/nllb-200-distilled-1.3B"
REVISION = "7be3e24664b38ce1cac29b8aeed6911aa0cf0576"
LANGUAGES = {"tr": "tur_Latn", "ru": "rus_Cyrl"}
ROLES = {
    "Server": ("Garson", "Официант"), "Visitor": ("Ziyaretçi", "Посетитель"),
    "Local": ("Yerel kişi", "Местный житель"), "Seller": ("Satıcı", "Продавец"),
    "Clerk": ("Görevli", "Служащий"), "Mum": ("Anne", "Мама"),
    "Teacher": ("Öğretmen", "Учитель"), "Student": ("Öğrenci", "Ученик"),
    "Staff": ("Personel", "Сотрудник"), "Agent": ("Temsilci", "Агент"),
    "Receptionist": ("Resepsiyon görevlisi", "Администратор"), "Sister": ("Kız kardeş", "Сестра"),
    "Assistant": ("Asistan", "Помощник"), "Friend": ("Arkadaş", "Друг"),
    "Supervisor": ("Yönetici", "Руководитель"), "Daughter": ("Kız evlat", "Дочь"),
    "Tutor": ("Eğitmen", "Преподаватель"), "Adviser": ("Danışman", "Консультант"),
    "Interviewer": ("Görüşmeci", "Интервьюер"), "Member A": ("Üye A", "Участник A"),
    "Member B": ("Üye B", "Участник B"), "Member": ("Üye", "Участник"),
    "Worker": ("Çalışan", "Работник"), "Volunteer": ("Gönüllü", "Волонтёр"),
    "Organiser": ("Organizatör", "Организатор"), "Partner": ("Ortak", "Партнёр"),
    "Administrator": ("Yönetici", "Администратор"), "Reviewer": ("İnceleyen", "Рецензент"),
    "Reader": ("Okur", "Читатель"), "Manager": ("Yönetici", "Менеджер"),
    "Colleague": ("İş arkadaşı", "Коллега"), "Venue": ("Mekan yetkilisi", "Представитель площадки"),
    "Lead": ("Ekip lideri", "Руководитель"), "Developer": ("Geliştirici", "Разработчик"),
    "Writer": ("Yazar", "Автор"), "Editor": ("Editör", "Редактор"),
    "Client": ("Müşteri", "Клиент"), "Designer": ("Tasarımcı", "Дизайнер"),
    "Contributor": ("Katkı sağlayan", "Автор материала"), "Participant": ("Katılımcı", "Участник"),
    "Coordinator": ("Koordinatör", "Координатор"), "Family member": ("Aile üyesi", "Член семьи"),
    "Author": ("Yazar", "Автор"), "Supporter": ("Destekçi", "Сторонник"),
    "Critic": ("Eleştirmen", "Критик"), "Analyst": ("Analist", "Аналитик"),
    "Translator": ("Çevirmen", "Переводчик"), "Director": ("Direktör", "Директор"),
}


def body_and_role(item):
    if item["kind"] == "dialogue":
        match = re.match(r"^([^:\n]{1,40}):\s*(.+)$", item["en"])
        if match:
            return normalize(match[2]), match[1]
    return normalize(item["en"]), None


def local_role(role, language):
    return ROLES.get(role, (role, role))[0 if language == "tr" else 1]


def cache_key(language, text):
    return hashlib.sha256(f"{language}\n{normalize(text)}".encode()).hexdigest()


def split_input(text, tokenizer, budget=240):
    """Never silently truncate; prefer complete sentences, then split an oversized sentence by words."""
    protected = text
    abbreviations = ["Mr.", "Mrs.", "Ms.", "Dr.", "e.g.", "i.e.", "a.m.", "p.m."]
    for abbr in abbreviations:
        protected = protected.replace(abbr, abbr.replace(".", "∯"))
    # NLLB is a sentence translator: never let a multi-sentence input lose later sentences.
    sentences = re.split(r'''(?:(?<=[.!?…])|(?<=[.!?…]["”'’]))\s+''', protected)
    out = []
    for sentence in sentences:
        sentence = sentence.replace("∯", ".")
        if len(tokenizer.encode(sentence)) <= budget:
            out.append(sentence)
            continue
        current = ""
        for word in sentence.split():
            candidate = (current + " " + word).strip()
            if current and len(tokenizer.encode(candidate)) > budget:
                out.append(current)
                current = word
            else:
                current = candidate
        if current:
            out.append(current)
    if normalize(" ".join(out)) != normalize(text) or any(len(tokenizer.encode(s)) > budget for s in out):
        raise ValueError("cannot segment without losing or truncating source text")
    return out


def quality_issues(source, target, language):
    issues = []
    if not target.strip():
        return ["empty"]
    if any(tag in target for tag in ["<unk>", "eng_Latn", "tur_Latn", "rus_Cyrl", "<s>", "</s>"]):
        issues.append("model_artifact")
    if len(source) > 25 and not (0.55 if len(source) > 70 else 0.4) <= len(target) / len(source) <= 3.5:
        issues.append("length_ratio")
    if source.casefold() == target.casefold() and len(source.split()) > 3:
        issues.append("copied_source")
    if language == "ru" and re.search(r"[a-zA-Z]", source) and not re.search(r"[А-Яа-яЁё]", target):
        if len(re.findall(r"[A-Za-z]{2,}", source)) > 1:
            issues.append("russian_script")
    # Flag changed literal numerals, leaving legitimate localized grouping for review.
    if collections.Counter(re.findall(r"\d+", source)) != collections.Counter(re.findall(r"\d+", target)):
        issues.append("numerals")
    if language == "ru" and re.search(r"\b(?:not|never|cannot|no)\b|n['’]t\b", source, re.I):
        if not re.search(r"\b(?:не|нет|никогда|без|нельзя|ни|никто|ничего|никак|никакой|никаких|ничем|нигде)\b", target, re.I):
            issues.append("negative_meaning")
    # High-impact lexical distinctions in the curriculum's beginner material.
    anchors = {"surname": ("soyad", "фамил"), "spell": ("harf", "букв")}
    for word, expected in anchors.items():
        if re.search(rf"\b{word}\b", source, re.I) and expected[0 if language == "tr" else 1] not in target.casefold():
            issues.append(f"meaning_{word}")
    return issues


def prepare_model(root):
    from huggingface_hub import snapshot_download
    from ctranslate2.converters import TransformersConverter
    original = snapshot_download(repo_id=MODEL, revision=REVISION, local_dir=root / "original", allow_patterns=["config.json", "pytorch_model.bin", "tokenizer*", "special_tokens_map.json", "sentencepiece.bpe.model", "generation_config.json", "README.md"])
    converted = root / "ct2-int8"
    if not (converted / "model.bin").exists():
        converter = TransformersConverter(str(original), load_as_float16=True, low_cpu_mem_usage=True, copy_files=["tokenizer.json", "tokenizer_config.json", "special_tokens_map.json", "sentencepiece.bpe.model"])
        converter.convert(str(converted), quantization="int8")
    return converted


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--existing", type=Path, default=Path("backend/content/study-translations.json"))
    parser.add_argument("--models", type=Path, default=Path("generated/translation-models/nllb-1.3b"))
    parser.add_argument("--prepare-model", action="store_true")
    parser.add_argument("--output", type=Path, default=Path("generated/study-completion/proposed.json"))
    parser.add_argument("--cache", type=Path, default=Path("generated/study-completion/translation-cache.json"))
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--editorial-edits", type=Path, help="Explicit EN-body/EN-sentence to TR/RU draft corrections; never implies human approval")
    args = parser.parse_args()
    import ctranslate2
    from transformers import AutoTokenizer
    model_path = prepare_model(args.models) if args.prepare_model else args.models / "ct2-int8"
    tokenizer = AutoTokenizer.from_pretrained(str(model_path), src_lang="eng_Latn", use_fast=False)
    translator = ctranslate2.Translator(str(model_path), device="cpu", compute_type="int8", intra_threads=args.threads)
    source = json.loads(args.source.read_text())
    proposal = json.loads(args.existing.read_text())
    edits = json.loads(args.editorial_edits.read_text()) if args.editorial_edits else {}
    cache = json.loads(args.cache.read_text()) if args.cache.exists() else {"model": MODEL, "revision": REVISION, "translations": {}}
    if cache["model"] != MODEL or cache["revision"] != REVISION:
        raise ValueError("translation cache belongs to a different model revision")
    pending = {}
    targets = []
    for lesson in source["lessons"]:
        for item in lesson["items"]:
            body, role = body_and_role(item)
            for language in LANGUAGES:
                if item["translations"][language]["text"]:
                    continue
                existing = proposal["items"].get(item["id"], {})
                if existing.get("source_sha256") == item["source_sha256"] and existing.get(language):
                    continue
                if not body:
                    raise ValueError(f"missing native-only source cannot be machine-translated: {item['id']}")
                segments = split_input(body, tokenizer)
                keys = []
                for segment in segments:
                    key = cache_key(language, segment)
                    keys.append(key)
                    if key not in cache["translations"]:
                        pending.setdefault(key, {"text": segment, "language": language})
                targets.append((item, language, role, keys))
    print(json.dumps({"missing_occurrences": len(targets), "uncached_segments": len(pending)}), flush=True)
    for language, tag in LANGUAGES.items():
        jobs = [(k, job) for k, job in pending.items() if job["language"] == language]
        # Similar-length buckets reduce decoder padding while preserving source identity.
        jobs.sort(key=lambda row: len(tokenizer.encode(row[1]["text"])))
        for offset in range(0, len(jobs), 24):
            batch = jobs[offset:offset + 24]
            tokens = [tokenizer.convert_ids_to_tokens(tokenizer.encode(job["text"])) for _, job in batch]
            results = translator.translate_batch(tokens, target_prefix=[[tag]] * len(batch), beam_size=4, max_input_length=0, max_decoding_length=512, return_scores=True)
            for (key, job), result in zip(batch, results):
                hypothesis = result.hypotheses[0]
                if len(hypothesis) >= 511:
                    raise ValueError("translation may have reached decoding limit")
                text = tokenizer.decode(tokenizer.convert_tokens_to_ids(hypothesis[1:] if hypothesis[0] == tag else hypothesis), skip_special_tokens=True).strip()
                if not text:
                    raise ValueError(f"empty model translation for {language}: {job['text']!r}; tokens={hypothesis!r}")
                cache["translations"][key] = {"text": text, "language": language, "source": job["text"], "score": result.scores[0]}
            atomic(args.cache, json.dumps(cache, ensure_ascii=False, indent=2).encode())
            print(json.dumps({"language": language, "processed": min(offset + 24, len(jobs)), "total": len(jobs)}), flush=True)
    report = []
    for item, language, role, keys in targets:
        body = body_and_role(item)[0]
        edited = False
        if body in edits and language in edits[body]:
            text = edits[body][language]
            method = "authored"
        else:
            parts = []
            for key in keys:
                row = cache["translations"][key]
                correction = edits.get(row["source"], {}).get(language)
                edited = edited or correction is not None
                part = correction if correction is not None else row["text"]
                # NLLB occasionally adds subtitle-style leading dashes. They are
                # not part of these source utterances and must not be narrated.
                if not row["source"].startswith(("-", "—", "–")):
                    part = re.sub(r"^[-—–]\s+", "", part)
                parts.append(part)
            text = " ".join(parts)
            method = "model_assisted_edit" if edited else "machine_translation"
        issues = quality_issues(body, text, language)
        if issues:
            report.append({"id": item["id"], "language": language, "en": item["en"], "text": text, "issues": issues})
        if role:
            text = f"{local_role(role, language)}: {text}"
        entry = proposal["items"].setdefault(item["id"], {"source_sha256": item["source_sha256"]})
        if entry["source_sha256"] != item["source_sha256"]:
            raise ValueError(f"stale existing overlay: {item['id']}")
        entry[language] = text
        entry["source_en"] = item["en"]
        entry.setdefault("methods", {})[language] = method
    proposal["editorial_status"] = "mixed_draft_not_human_reviewed"
    proposal["translation_generation"] = {"model": MODEL, "revision": REVISION, "quantization": "int8", "engine": f"CTranslate2 {ctranslate2.__version__}", "beam_size": 4, "license": "CC-BY-NC-4.0", "model_card": f"https://huggingface.co/{MODEL}"}
    atomic(args.output, (json.dumps(proposal, ensure_ascii=False, indent=2) + "\n").encode())
    atomic(args.output.with_suffix(".qa.json"), json.dumps(report, ensure_ascii=False, indent=2).encode())
    print(json.dumps({"proposed_occurrences": len(targets), "qa_flags": len(report), "output": str(args.output)}), flush=True)


if __name__ == "__main__":
    main()
