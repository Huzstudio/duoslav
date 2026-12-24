# Duoslav frontend

Next.js 16 + TypeScript + Tailwind 4. Turkish and Russian interface. Talks to the Rust API under `/api/v1`.

## Commands

```bash
npm ci
npm run dev            # real API mode; set DUOSLAV_API_PROXY to the backend origin (see .env.example)
npm run dev:fixtures   # DEVELOPMENT ONLY: in-browser fixture adapter, permanently bannered
npm run typecheck && npm run lint && npm test
npm run build          # production build (refuses NEXT_PUBLIC_API_MODE=fixtures)
npm run api:types      # regenerate src/lib/api/schema.d.ts from the OpenAPI contract
npm run fixtures       # rebuild src/dev/fixtures/content.json from .assets (read-only)
```

## Layout

- `src/app` routes: `(auth)` login/register/recovery/verification, `onboarding`, `(app)` shell pages, `lesson/[id]`, `session/[id]`.
- `src/components/ui` shared design system (Button, Field/Input, Card, Dialog, Alert, states, progress, Switch, Segmented, ChoiceCard).
- `src/components/lesson` lesson intro, player, question types, feedback, results; `src/components/media` audio and microphone.
- `src/lib/api` view model (`types.ts`), `ApiClient` interface, HTTP adapter over the generated contract (`schema.d.ts`).
- `src/dev` fixture adapter and data; only loaded when `NEXT_PUBLIC_API_MODE=fixtures` outside production.
- `src/i18n` typed `tr`/`ru` catalogs. Design tokens live in `src/app/globals.css` only.

## Configuration

Only `NEXT_PUBLIC_TURNSTILE_SITE_KEY` and `NEXT_PUBLIC_OAUTH_PROVIDERS` reach the browser. Turnstile tokens are validated by the backend; Resend and R2 secrets never belong here.

## Kokoro listening

Kokoro-82M generates practice and teaching speech locally in a shared Web Worker. The first explicit listen downloads the q8 model; the browser may cache it. US/UK accent and slow-listening preferences apply to examples, readings, dialogue turns, vocabulary and practice audio. Dialogues alternate two voices. No API key or TTS server is needed. `audio.status=synthesized` remains the existing practice-only contract; recorded curriculum dictations are not enabled or relabelled as reviewed by this change.

Repeatable real-model Chromium smoke check (requires internet and Playwright Chromium):

```sh
# Terminal 1, development fixtures only; the banner remains visible:
npm run dev:fixtures -- --webpack -p 3300
# Terminal 2:
node scripts/check-kokoro.mjs
```

The script uses an isolated browser fixture account, generates real 24 kHz WAVs for both accents and dialogue speakers, compares normal/slow duration, and saves mobile/desktop screenshots and WAVs under ignored `test-results/kokoro-smoke/`. It does not test production authentication, backend persistence or human audio quality. Production compilation can be checked with `npm run build -- --webpack`; see `../docs/FRONTEND_STATUS.md` for the existing local Turbopack issue.

Upstream library/model: [Kokoro JavaScript](https://github.com/hexgrad/kokoro/tree/main/kokoro.js), [Kokoro-82M model](https://huggingface.co/hexgrad/Kokoro-82M), Apache-2.0. Model/voice files are fetched from Hugging Face and the WASM runtime from jsDelivr. `sharp` is overridden to 0.35.5 or newer to avoid known vulnerabilities in the inference library's Node-only image dependency.

## Turkish and Russian teaching audio

Contract 0.11.0 supplies aligned `teaching.multilingual` items and vocabulary `study` cards. The lesson and word-group screens offer Turkish, Russian or both alongside English. Native audio uses the backend's pre-generated Piper normal/slow WAVs through shared playback ownership; Turkish/Russian text is never sent to the English Kokoro model. Missing text/audio is explicit. English source matching prevents translated arrays reordered in another locale from attaching the wrong meaning. Existing backends without the optional fields still render the original teaching UI.

The backend workstream's `docs/MULTILINGUAL_STUDY.md` documents voice licenses, the user's confirmed personal/non-commercial use, source-hash-bound editorial additions, pack generation, read-only current-database export and `STUDY_AUDIO_DIR`. A pack is needed for native playback. The frontend does not download Piper models or silently use device voices.

For a real API/local disposable-account smoke check, start the backend with a complete audio pack and the frontend with `DUOSLAV_API_PROXY` pointing to it. Supply that synthetic account's session only through the environment:

```sh
DUOSLAV_STUDY_SMOKE_COOKIE='your-disposable-test-session' node scripts/check-study-audio.mjs
```

This loopback-only script verifies both native languages, normal/slow WAV responses, reading translations, vocabulary cards and responsive views. It writes screenshots and two audio samples into ignored `test-results/study-audio/`. It does not create a login bypass, change progress, publish content or assess human audio quality.
