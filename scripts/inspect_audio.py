#!/usr/bin/env python3
"""Read-only MP3 technical metadata. Run with uv run --with mutagen python scripts/inspect_audio.py."""

import hashlib
import json
from pathlib import Path
from mutagen.mp3 import MP3

root = Path(__file__).resolve().parents[1]
rows = []
for path in sorted(
    (root / ".assets/English_Vocabulary_Pre_Intermediate_corrected_3").glob("*.mp3")
):
    audio = MP3(path)
    rows.append(
        {
            "path": str(path.relative_to(root)),
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "duration_seconds": round(audio.info.length, 2),
            "sample_rate": audio.info.sample_rate,
            "channels": audio.info.channels,
            "embedded_transcript": any(
                str(k).startswith(("USLT", "SYLT")) for k in (audio.tags or {})
            ),
            "mapping_status": "unverified",
            "question_ids": [],
        }
    )
(root / "backend/content/audio-inspection.json").write_text(
    json.dumps(rows, ensure_ascii=False, indent=2) + "\n"
)
print(
    f"Inspected {len(rows)} MP3s; no mapping is inferred from filenames or technical metadata."
)
