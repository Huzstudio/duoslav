//! Adaptive learning engine: classifies mistakes, keeps per-topic mastery and review schedules,
//! and composes the daily session. A "topic" is a lesson (each lesson teaches one point).
//! Decisions are deterministic and live in the pure submodules; `store` persists them and `api`
//! serves them. No language model is involved.
pub mod api;
pub mod errors;
pub mod generate;
pub mod plan;
pub mod speaking;
pub mod store;
pub mod tags;
pub mod topic;
pub mod vocab;

use errors::ErrorType;

/// Short, level-appropriate reminder shown after a classified mistake (the question's own
/// explanation still follows). Contrast examples make the confusion visible.
pub fn hint(error: ErrorType, locale: &str) -> &'static str {
    let ru = locale == "ru";
    match error {
        ErrorType::ToBeVsDo => {
            if ru {
                "С глаголами действия (like, work, live) вопросы и отрицания строятся с do/does: Do you like coffee? С прилагательными, профессиями и местом — be: Are you tired?"
            } else {
                "Eylem fiilleriyle (like, work, live) soru ve olumsuzda do/does kullanılır: Do you like coffee? Sıfat, meslek ve yer bildirirken be gelir: Are you tired?"
            }
        }
        ErrorType::DoDoesConfusion => {
            if ru {
                "he/she/it — does; I/you/we/they — do. После does глагол без -s: Does she work here?"
            } else {
                "he/she/it ile does, I/you/we/they ile do. does'tan sonra fiil -s almaz: Does she work here?"
            }
        }
        ErrorType::DidVsDo => {
            if ru {
                "О прошлом спрашиваем с did, глагол в начальной форме: Did you go there yesterday?"
            } else {
                "Geçmişi sorarken did kullanılır, fiil yalın kalır: Did you go there yesterday?"
            }
        }
        ErrorType::SubjectPronoun => {
            if ru {
                "Перед глаголом стоит подлежащее: I, you, he, she, it, we, they. He is my friend."
            } else {
                "Fiilden önce özne zamiri gelir: I, you, he, she, it, we, they. He is my friend."
            }
        }
        ErrorType::ObjectPronoun => {
            if ru {
                "После глагола или предлога — объектная форма: me, him, her, us, them. I see him every day."
            } else {
                "Fiilden veya edattan sonra nesne zamiri gelir: me, him, her, us, them. I see him every day."
            }
        }
        ErrorType::Possessive => {
            if ru {
                "Принадлежность: my, your, his, her, its, our, their + существительное. This is her bag."
            } else {
                "Sahiplik için isimden önce my, your, his, her, its, our, their gelir: This is her bag."
            }
        }
        ErrorType::WordOrder => {
            if ru {
                "Проверь порядок слов: подлежащее → глагол → дополнение; в вопросе вспомогательный глагол идёт перед подлежащим."
            } else {
                "Sözcük sırasını kontrol et: özne → fiil → nesne; soruda yardımcı fiil öznenin önüne geçer."
            }
        }
        ErrorType::QuestionForm => {
            if ru {
                "В вопросе вспомогательный глагол стоит перед подлежащим: Are you from Izmir? Do you like tea?"
            } else {
                "Soruda yardımcı fiil özneden önce gelir: Are you from Izmir? Do you like tea?"
            }
        }
        ErrorType::Article => {
            if ru {
                "a — перед согласным звуком, an — перед гласным; the — когда понятно, о чём речь. She is a doctor. an apple."
            } else {
                "Ünsüz sesten önce a, ünlü sesten önce an; belli olan şey için the. She is a doctor. an apple."
            }
        }
        ErrorType::Plural => {
            if ru {
                "После чисел и these/those существительное во множественном числе: two cats."
            } else {
                "Sayılardan ve these/those'tan sonra isim çoğul olur: two cats."
            }
        }
        ErrorType::Preposition => {
            if ru {
                "Проверь предлог: in — город/страна, on — улица/день, at — точное место/время."
            } else {
                "Edatı kontrol et: in şehir/ülke, on sokak/gün, at belirli yer/saat için."
            }
        }
        ErrorType::VerbForm => {
            if ru {
                "Проверь форму глагола: he/she/it в Present Simple получает -s: She likes tea."
            } else {
                "Fiilin biçimini kontrol et: Present Simple'da he/she/it ile fiil -s alır: She likes tea."
            }
        }
        ErrorType::Tense => {
            if ru {
                "Время не совпадает с контекстом: yesterday/last week — прошедшее время: I worked yesterday."
            } else {
                "Zaman bağlamla uyuşmuyor: yesterday/last week varsa geçmiş zaman kullan: I worked yesterday."
            }
        }
        ErrorType::Spelling => {
            if ru {
                "Почти правильно — проверь написание слова."
            } else {
                "Neredeyse doğru — sözcüğün yazımını kontrol et."
            }
        }
        ErrorType::Vocabulary => {
            if ru {
                "Здесь нужно другое слово; посмотри правильный ответ и пример."
            } else {
                "Burada başka bir sözcük gerekiyor; doğru cevaba ve örneğe bak."
            }
        }
        ErrorType::ThisThatTheseThose => {
            if ru {
                "this/that — один предмет, these/those — несколько; this/these — близко, that/those — далеко."
            } else {
                "Tekil için this/that, çoğul için these/those; yakın için this/these, uzak için that/those."
            }
        }
        ErrorType::NegativeForm => {
            if ru {
                "Смысл изменился: проверь, нужно ли отрицание (not, don't, isn't)."
            } else {
                "Anlam değişti: olumsuzluk (not, don't, isn't) gerekip gerekmediğini kontrol et."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_error_type_has_both_hints() {
        for e in ErrorType::ALL {
            assert!(!hint(e, "tr").is_empty() && !hint(e, "ru").is_empty());
            assert_ne!(hint(e, "tr"), hint(e, "ru"));
        }
    }
}
