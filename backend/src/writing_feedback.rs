//! Local spelling/style feedback; no semantic, proficiency or pronunciation score.
use harper_core::{
    Dialect, Document,
    linting::{LintGroup, Linter},
    parsers::PlainEnglish,
    spell::FstDictionary,
};
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex};
static LINTER: LazyLock<Mutex<LintGroup>> = LazyLock::new(|| {
    Mutex::new(LintGroup::new_curated(
        FstDictionary::curated(),
        Dialect::American,
    ))
});
static CAPACITY: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
pub async fn evaluate(text: String, locale: String) -> crate::error::ApiResult<Value> {
    let permit = CAPACITY
        .try_acquire()
        .map_err(|_| crate::error::unavailable())?;
    // A maximum of one bounded 6,000-character analysis runs at a time.
    let result = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        feedback(&text, &locale)
    })
    .await
    .map_err(|_| crate::error::unavailable());
    result
}
pub fn feedback(text: &str, locale: &str) -> Value {
    let doc = Document::new_curated(text, &PlainEnglish);
    let mut lints = LINTER.lock().expect("local linter").lint(&doc);
    lints.sort_by_key(|l| (l.span.start, l.priority));
    let chars: Vec<char> = text.chars().collect();
    let issues:Vec<Value>=lints.iter().take(30).map(|l|json!({"start":l.span.start,"end":l.span.end,"text":l.get_str(&chars),"message":l.message,"suggestions":l.suggestions.iter().take(3).map(|s|format!("{s}")).collect::<Vec<_>>()})).collect();
    let words = text.split_whitespace().count();
    let sentences = text
        .split(['.', '!', '?'])
        .filter(|s| !s.trim().is_empty())
        .count();
    let ru = locale == "ru";
    let strengths = if ru {
        format!(
            "Текст сохранён: {words} слов, {sentences} предложений. Проверка выполнена локально."
        )
    } else {
        format!(
            "Metnin kaydedildi: {words} kelime, {sentences} cümle. Kontrol yerel olarak tamamlandı."
        )
    };
    let improvements = if ru {
        format!(
            "Найдено замечаний: {}. Проверьте предложения ниже. Автоматическая проверка не оценивает полноту ответа, смысл или уровень CEFR.",
            lints.len()
        )
    } else {
        format!(
            "{} dil önerisi bulundu. Aşağıdaki önerileri kontrol et. Otomatik kontrol, görevi karşılama düzeyini, anlamı veya CEFR seviyesini ölçmez.",
            lints.len()
        )
    };
    json!({"strengths":strengths,"improvements":improvements,"revised_example":"","reviewer_type":"local_automatic","expert_certification":false,"engine":"harper-core-3.0.0","word_count":words,"sentence_count":sentences,"issues":issues})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_real_errors_without_inventing_a_score() {
        let f = feedback("This is an test. I recieve a letter every day.", "tr");
        assert!(!f["issues"].as_array().unwrap().is_empty());
        assert!(f.get("score").is_none());
        assert_eq!(f["reviewer_type"], "local_automatic");
        assert!(f["revised_example"].as_str().unwrap().is_empty());
    }
}
