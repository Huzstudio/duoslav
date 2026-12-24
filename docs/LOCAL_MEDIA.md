# Ready course audio and local evaluation

Release scope: 335 published lesson sources, including six original C2 units. C2 is a teaching target, not certification. Every vocabulary card now has an English example and Turkish/Russian teaching text. The supplemental catalogue exposes 14 dialogue missions and 69 irregular verbs.

The offline builder uses pinned Kokoro-82M on MLX for English (US/UK primary voices and two secondary dialogue speakers), Piper for Turkish/Russian, and mono 64 kbps MP3 encoding. English slow playback uses pitch-preserving playback rate. Native slow clips retain Piper timing, with pitch-preserving processing for unusually short pairs. Production does not download or run a speech model in the browser.

`catalogue.json` is private deployment metadata, not an API download. Hash-addressed MP3 files are published to R2 under `course-audio/v1/`; a complete server mirror serves same-origin playback, byte ranges, ETags and immutable browser caching. R2 public/custom-domain configuration is absent; this does not claim Cloudflare edge caching. Learner recordings never enter this public catalogue or bucket prefix.

Run `scripts/audit_ready_audio.py` with the catalogue and Rust study export before activation. Activate a complete versioned directory, then recreate the API to refresh its read-only mount. Preserve previous packs and source lesson versions. Retired clip metadata keeps previously published hash URLs available in subsequent builds. The old native WAV route remains available for compatibility.

Writing uses local Harper 3.0.0 for spelling, grammar and style suggestions. It does not certify meaning, task completion or CEFR level. Automatic feedback is separate from scored lesson answers, and does not fabricate XP or human approval. `backfill-writing-feedback` upgrades pending legacy submissions without changing text, staff feedback or rewards.

Speech recordings are bounded to 3 MiB and 30 seconds, processed one at a time by pinned whisper.cpp 1.8.3/base.en-q5_1. Temporary recording bytes are removed after processing or failure; stale jobs expire, and private transcripts are retained for seven days. Owner authorization applies to job access. Results compare recognized words in order and explicitly provide no pronunciation score. Model binaries and recipe hashes are pinned in `backend/content/speech-model.json`.

Downloaded lessons are explicitly stored on the device (maximum five). Private answer queues retain operation IDs and immutable session versions, reauthenticate before synchronization, and receive accuracy/XP only from the server. Session expiry preserves pending work; explicit logout/account deletion clears local packages. No authenticated API responses are cached by the service worker. Only the public offline shell, hashed static assets and explicitly downloaded public recordings enter Cache Storage.

Opt-in, verified learners can receive one daily email reminder at 19:00 in their saved timezone, provided they have not practised that day. Jobs are deduplicated by account/local date, bounced recipients are excluded and consent is rechecked before sending. Provider acceptance is separate from delivery. Google and Apple OAuth are excluded by the user's instruction.

## Model and dataset notices

- Kokoro-82M: Apache-2.0; MLX snapshot `a71e4d38b236d968966a2002c4c895dbd12b1c3c`. [Model card](https://huggingface.co/mlx-community/Kokoro-82M-bf16).
- Piper 1.8.0: GPL-3.0. [Runtime source](https://github.com/OHF-Voice/piper1-gpl). Per-model cards and pinned source hashes remain in the native builder manifest.
- Turkish DFKI voice: CC BY-NC-SA 4.0 dataset; [DFKI source](https://github.com/marytts/dfki-ot-data/). Personal/non-commercial scope was explicitly selected by the user.
- Russian Denis: CC0 dataset; [voice datasets](https://github.com/OHF-Voice/voice-datasets). Retain model-card notices about upstream fine-tuning sources.
- Local translation drafts: facebook/nllb-200-distilled-1.3B, CC BY-NC 4.0; [model card](https://huggingface.co/facebook/nllb-200-distilled-1.3B). Source-bound authored corrections do not imply human expert approval.
- Harper: Apache-2.0; [source](https://github.com/automattic/harper).
- whisper.cpp and converted Whisper models: MIT; [runtime source](https://github.com/ggml-org/whisper.cpp), [model repository](https://huggingface.co/ggerganov/whisper.cpp).

Do not publish model weights, credentials, learner uploads, database dumps or the private audio catalogue to the public media prefix.
