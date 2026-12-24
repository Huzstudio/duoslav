//! Synthetic non-curriculum fixture. Never imported into current_lessons or R2.
use crate::{
    AppState,
    content::{Lesson, Question},
    error::*,
};
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
pub const ID: &str = "__test_listening__";
pub const VERSION: &str = "synthetic-listening-v1";
pub fn gate(state: &AppState, id: &str) -> ApiResult<()> {
    if id == ID && (state.config.production || !state.config.tests.audio_fixture) {
        return Err(missing());
    }
    Ok(())
}
pub fn lesson() -> Lesson {
    let q =
        |id: &str, kind: &str, prompt: &str, answer: Vec<String>, availability: &str| Question {
            id: id.into(),
            kind: kind.into(),
            prompt: prompt.into(),
            answers: answer,
            explanation:
                "TEST ONLY: fixture transport and skip behavior; no listening skill is assessed."
                    .into(),
            options: vec![],
            words: vec![],
            strict_spelling: true,
            availability: availability.into(),
            ru: Value::Null,
            source_prompt: None,
        };
    Lesson{id:ID.into(),legacy_id:0,level:"P0".into(),title:"[TEST ONLY] Synthetic listening skip fixture".into(),recall:"Not curriculum. A generated tone is not English audio.".into(),explanation:"TEST ONLY: type test for the control activity, then use I cannot listen now for the synthetic tone. The tone is never assessed as a correct answer.".into(),content_version:VERSION.into(),translation_status:"unreviewed".into(),questions:vec![q("fixture-control","fill","[TEST ONLY] Type test.",vec!["test".into()],"ready"),q("fixture-listening","dict","[TEST ONLY] Synthetic tone — not speech. Use I cannot listen now.",vec![],"requires_media")],material:json!({"kind":"skills","test_only":true}),ru_material:None}
}
pub async fn seed(state: &AppState) -> ApiResult<()> {
    gate(state, ID)?;
    // No current pointer: public curriculum, placement, vocabulary and editor lists exclude it.
    sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(ID).bind(VERSION).bind(serde_json::to_value(lesson()).unwrap()).execute(&state.pool).await?;
    Ok(())
}
pub fn project(l: &Lesson, value: &mut Value) {
    if l.id != ID {
        return;
    }
    value["test_only"] = json!(true);
    for q in value["questions"].as_array_mut().unwrap() {
        if q["id"] == "fixture-listening" {
            // Verified means only deterministic fixture bytes, never verified curriculum speech.
            q["availability"] = json!("ready");
            q["assessment_mode"] = json!("media_dependent");
            q["audio"] = json!({"status":"verified","url":"/api/v1/test-fixtures/listening.wav","slow_url":null,"test_only":true,"provenance":"synthetic_test_fixture"});
        }
    }
}
pub async fn audio(State(state): State<AppState>) -> ApiResult<Response> {
    gate(&state, ID)?;
    let samples = 2400u32;
    let bytes = samples * 2;
    let mut wave = Vec::with_capacity(44 + bytes as usize);
    wave.extend_from_slice(b"RIFF");
    wave.extend_from_slice(&(36 + bytes).to_le_bytes());
    wave.extend_from_slice(b"WAVEfmt ");
    wave.extend_from_slice(&16u32.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&24000u32.to_le_bytes());
    wave.extend_from_slice(&48000u32.to_le_bytes());
    wave.extend_from_slice(&2u16.to_le_bytes());
    wave.extend_from_slice(&16u16.to_le_bytes());
    wave.extend_from_slice(b"data");
    wave.extend_from_slice(&bytes.to_le_bytes());
    for i in 0..samples {
        let sample = ((i as f32 * std::f32::consts::TAU * 440.0 / 24000.0).sin() * 2000.0) as i16;
        wave.extend_from_slice(&sample.to_le_bytes());
    }
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "audio/wav"),
            (
                axum::http::HeaderName::from_static("x-lingo-test-only"),
                "synthetic-non-curriculum",
            ),
        ],
        wave,
    )
        .into_response())
}
