#!/bin/sh
# Installed release helper. Explicit project/paths prevent accidentally touching another app.
set -eu
: "${DUOSLAV_SERVER_ROOT:?Set DUOSLAV_SERVER_ROOT to the verified installed release tree}"
: "${DUOSLAV_COMPOSE_PROJECT:?Set DUOSLAV_COMPOSE_PROJECT to the verified Compose project}"
case "$DUOSLAV_SERVER_ROOT" in /*) ;; *) echo "DUOSLAV_SERVER_ROOT must be absolute" >&2; exit 1 ;; esac
release_root="$DUOSLAV_SERVER_ROOT/current"
test -f "$release_root/compose.yaml"
test -f "$DUOSLAV_SERVER_ROOT/shared/production.env"
set -- --profile web "$@"
# Release-specific image pins contain image names only; keep shared provider
# configuration untouched and make image rollback follow the release pointer.
if test -f "$release_root/deploy/images.env"; then
  set -- --env-file "$release_root/deploy/images.env" "$@"
fi
# Opt in only after a complete versioned pack has been installed. Never mount a
# missing directory (Docker would otherwise create an empty root-owned path).
audio_root="$DUOSLAV_SERVER_ROOT"/shared/study-audio/current
if test -f "$audio_root/manifest.json"; then
  export STUDY_AUDIO_HOST_DIR="$audio_root"
  set -- -f "$release_root/deploy/compose.study-audio.yaml" "$@"
fi
ready_root="$DUOSLAV_SERVER_ROOT"/shared/ready-audio/current
speech_root="$DUOSLAV_SERVER_ROOT"/shared/speech-models
if test -f "$release_root/deploy/compose.ready-media.yaml" && test -f "$ready_root/catalogue.json" && test -f "$speech_root/ggml-base.en-q5_1.bin"; then
  export READY_AUDIO_HOST_DIR="$ready_root"
  export SPEECH_MODEL_HOST_DIR="$speech_root"
  set -- -f "$release_root/deploy/compose.ready-media.yaml" "$@"
fi
exec docker compose -p "$DUOSLAV_COMPOSE_PROJECT" --env-file "$DUOSLAV_SERVER_ROOT/shared/production.env" -f "$release_root/compose.yaml" -f "$release_root/deploy/compose.host-edge.yaml" "$@"
