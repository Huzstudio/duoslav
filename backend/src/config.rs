use std::env;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnstileMode {
    #[default]
    Strict,
    OfficialTest,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmailMode {
    #[default]
    Resend,
    Outbox,
}
#[derive(Clone, Debug, Default)]
pub struct TestConfig {
    pub turnstile: TurnstileMode,
    pub email: EmailMode,
    pub audio_fixture: bool,
}
pub const TEST_SECRETS: [&str; 3] = [
    "1x0000000000000000000000000000000AA",
    "2x0000000000000000000000000000000AA",
    "3x0000000000000000000000000000000AA",
];
#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub origin: String,
    pub production: bool,
    pub tests: TestConfig,
    pub turnstile_secret: Option<String>,
    pub turnstile_hostname: Option<String>,
    pub resend_key: Option<String>,
    pub resend_from: Option<String>,
    pub resend_webhook_secret: Option<String>,
}
impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_values(|key| env::var(key).ok())
    }
    pub fn from_values(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let value = |key| get(key).filter(|s| !s.is_empty());
        let environment = value("APP_ENV").unwrap_or_else(|| "development".into());
        if !["development", "test", "production"].contains(&environment.as_str()) {
            return Err("APP_ENV must be development, test or production".into());
        }
        let production = environment == "production";
        let origin = value("APP_BASE_URL").unwrap_or_else(|| "http://localhost:3000".into());
        let url =
            reqwest::Url::parse(&origin).map_err(|_| "APP_BASE_URL must be an HTTP(S) origin")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.origin().ascii_serialization() != origin
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(
                "APP_BASE_URL must be a canonical origin without a path or credentials".into(),
            );
        }
        if production && url.scheme() != "https" {
            return Err("production APP_BASE_URL must use HTTPS".into());
        }
        let turnstile = match value("TURNSTILE_MODE").as_deref().unwrap_or("strict") {
            "strict" => TurnstileMode::Strict,
            "official-test" => TurnstileMode::OfficialTest,
            _ => return Err("TURNSTILE_MODE must be strict or official-test".into()),
        };
        let email = match value("EMAIL_DELIVERY_MODE").as_deref().unwrap_or("resend") {
            "resend" => EmailMode::Resend,
            "outbox" => EmailMode::Outbox,
            _ => return Err("EMAIL_DELIVERY_MODE must be resend or outbox".into()),
        };
        let audio_fixture = match value("TEST_AUDIO_FIXTURE").as_deref().unwrap_or("false") {
            "false" => false,
            "true" => true,
            _ => return Err("TEST_AUDIO_FIXTURE must be true or false".into()),
        };
        let tests = TestConfig {
            turnstile,
            email,
            audio_fixture,
        };
        let c = Self {
            database_url: value("DATABASE_URL").ok_or("DATABASE_URL is required")?,
            origin,
            production,
            tests,
            turnstile_secret: value("TURNSTILE_SECRET_KEY"),
            turnstile_hostname: value("TURNSTILE_EXPECTED_HOSTNAME"),
            resend_key: value("RESEND_API_KEY"),
            resend_from: value("RESEND_FROM_EMAIL"),
            resend_webhook_secret: value("RESEND_WEBHOOK_SECRET"),
        };
        let test_key = TEST_SECRETS.contains(&c.turnstile_secret.as_deref().unwrap_or(""));
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if production
            && (test_key
                || turnstile == TurnstileMode::OfficialTest
                || email == EmailMode::Outbox
                || audio_fixture)
        {
            return Err("production forbids official Turnstile test keys, official-test mode, outbox and test audio fixtures".into());
        }
        if (turnstile == TurnstileMode::OfficialTest || email == EmailMode::Outbox || audio_fixture)
            && !local
        {
            return Err("test-only configuration requires a loopback APP_BASE_URL".into());
        }
        match turnstile {
            TurnstileMode::OfficialTest => {
                if !test_key {
                    return Err(
                        "TURNSTILE_MODE=official-test requires an official Cloudflare test secret"
                            .into(),
                    );
                }
                if c.turnstile_hostname.as_deref() != Some("example.com") {
                    return Err("official-test requires TURNSTILE_EXPECTED_HOSTNAME=example.com (test provider response, not the browser origin)".into());
                }
            }
            TurnstileMode::Strict => {
                if test_key {
                    return Err("official test secrets require explicit TURNSTILE_MODE=official-test; strict mode is for real keys".into());
                }
                if c.turnstile_secret.is_some() && c.turnstile_hostname.is_none() {
                    return Err("TURNSTILE_EXPECTED_HOSTNAME is required when TURNSTILE_SECRET_KEY is configured".into());
                }
            }
        }
        if email == EmailMode::Outbox
            && (c.resend_key.is_some()
                || c.resend_from.is_some()
                || c.resend_webhook_secret.is_some())
        {
            return Err(
                "outbox forbids Resend credentials/sender configuration; it never sends email"
                    .into(),
            );
        }
        if audio_fixture {
            let db = reqwest::Url::parse(&c.database_url)
                .map_err(|_| "test audio fixture requires a valid DATABASE_URL")?;
            if environment != "test" || !db.path().ends_with("_test") {
                return Err("TEST_AUDIO_FIXTURE requires APP_ENV=test and a disposable database name ending in _test".into());
            }
        }
        if production
            && (c.turnstile_secret.is_none()
                || c.turnstile_hostname.is_none()
                || c.resend_key.is_none()
                || c.resend_from.is_none()
                || c.resend_webhook_secret.is_none())
        {
            return Err("production requires Turnstile and Resend configuration".into());
        }
        Ok(c)
    }
    pub fn email_available(&self) -> bool {
        self.tests.email == EmailMode::Outbox
            || (self.resend_key.is_some() && self.resend_from.is_some())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn config(changes: &[(&str, &str)]) -> Result<Config, String> {
        let mut v = std::collections::HashMap::from([
            ("DATABASE_URL", "postgres://localhost/duoslav_test"),
            ("APP_BASE_URL", "http://localhost:3300"),
        ]);
        v.extend(changes.iter().copied());
        Config::from_values(|k| v.get(k).map(|v| v.to_string()))
    }
    #[test]
    fn test_configuration_is_explicit_and_confined() {
        assert!(
            config(&[("TURNSTILE_SECRET_KEY", TEST_SECRETS[0])])
                .unwrap_err_string()
                .contains("official-test")
        );
        for env in ["development", "test"] {
            assert!(
                config(&[
                    ("APP_ENV", env),
                    ("TURNSTILE_MODE", "official-test"),
                    ("TURNSTILE_SECRET_KEY", TEST_SECRETS[0]),
                    ("TURNSTILE_EXPECTED_HOSTNAME", "example.com"),
                    ("EMAIL_DELIVERY_MODE", "outbox")
                ])
                .is_ok()
            );
        }
        for changes in [
            vec![("TURNSTILE_MODE", "disabled")],
            vec![("APP_ENV", "prod")],
            vec![("TURNSTILE_MODE", "official-test")],
            vec![
                ("EMAIL_DELIVERY_MODE", "outbox"),
                ("RESEND_API_KEY", "mixed"),
            ],
            vec![
                ("EMAIL_DELIVERY_MODE", "outbox"),
                ("APP_BASE_URL", "http://public.example"),
            ],
            vec![
                ("TURNSTILE_MODE", "official-test"),
                ("TURNSTILE_SECRET_KEY", TEST_SECRETS[0]),
                ("TURNSTILE_EXPECTED_HOSTNAME", "localhost"),
            ],
            vec![("TEST_AUDIO_FIXTURE", "true")],
        ] {
            assert!(config(&changes).is_err(), "{changes:?}");
        }
    }
    #[test]
    fn production_rejects_every_test_setting() {
        for changes in [
            vec![("TURNSTILE_MODE", "official-test")],
            vec![("EMAIL_DELIVERY_MODE", "outbox")],
            vec![("TEST_AUDIO_FIXTURE", "true")],
            vec![("TURNSTILE_SECRET_KEY", TEST_SECRETS[0])],
            vec![("TURNSTILE_SECRET_KEY", TEST_SECRETS[1])],
            vec![("TURNSTILE_SECRET_KEY", TEST_SECRETS[2])],
        ] {
            let mut v = vec![
                ("APP_ENV", "production"),
                ("APP_BASE_URL", "https://duoslav.example"),
            ];
            v.extend(changes);
            assert!(config(&v).is_err());
        }
    }
    trait ErrorString {
        fn unwrap_err_string(self) -> String;
    }
    impl ErrorString for Result<Config, String> {
        fn unwrap_err_string(self) -> String {
            match self {
                Err(e) => e,
                Ok(_) => panic!("expected configuration error"),
            }
        }
    }
}
