# Production completion — 2026-11-02

User authorization: complete remaining features, skip mandatory human review, deploy and commit/push. Follow-up: skip Google/Apple sign-in for now; use local evaluation, no paid external AI service. Existing provider credentials and learner progress must be preserved. Never substitute speech-recognition similarity for a pronunciation score or claim human approval.

Release work:
- [x] Separate listening catalogue and focused persisted practice sessions.
- [x] Pre-generated Kokoro English audio, compressed native audio, R2 publication and versioned cacheable playback; no model download on the learning path.
- [x] Enable all 179 original dictations with generated-audio mappings and server grading.
- [x] Complete the 302 missing vocabulary examples with TR/RU teaching and audio.
- [x] Local automatic writing feedback and completion; no human queue blocking learners.
- [x] Local speech transcription and word-level feedback, bounded server resources.
- [x] Remove independent-human publication gates while retaining administrator authorization and content validation.
- [x] C2 original course and consistent level/contract/UI support.
- [x] Dedicated branching dialogues and irregular-verb learning.
- [x] Offline study packages and replay-safe progress synchronization.
- [x] Opt-in daily reminders using existing transactional provider, deduplicated.
- [x] Mobile/desktop integration, privacy/isolation/idempotency, media audit, deployment rollback and production smoke.
- [x] Commit/push all completed work; record final exact runtime revisions and limits.

Google/Apple OAuth is explicitly excluded by the user. Production readiness is supported by executed checks, not by removing metadata or fabricating assessment results.


Completed live on 2026-11-03: runtime EDF3113/B34FC47, release configuration 611e557. Public smoke, all 670 localized lesson responses, 24 downloaded native MP3 samples, actual production-host isolated ASR, 28,120 R2 object checks and progress-preservation fingerprints passed. Build/configuration follow-ups and exact inventory are in STATUS.md. Both agent branches are committed and pushed; main remains unmerged. C2 has six initial units. Human review, real Safari/iOS/device verification and external OAuth are not represented as completed; OAuth is excluded, human review is explicitly not required, device verification remains a stated limitation.
