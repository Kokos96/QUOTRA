/// Centralized redaction and sanitization for error messages, logs, and crash reports.
/// Ensures access tokens, JWTs, API keys, cookies, and long raw API bodies never leak.
pub fn sanitize_sensitive(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(256));
    let mut tokens = input.split_whitespace().peekable();

    while let Some(word) = tokens.next() {
        if !out.is_empty() {
            out.push(' ');
        }
        let lower = word.to_ascii_lowercase();

        // Redact "Bearer <token>" or "Authorization: <val>"
        if lower == "bearer" || lower == "authorization:" || lower == "cookie:" || lower == "set-cookie:" {
            out.push_str(word);
            if tokens.next().is_some() {
                out.push_str(" [REDACTED]");
            }
            continue;
        }

        // Redact key=value or key:value pairs for sensitive keys
        if let Some(redacted) = redact_kv_word(word) {
            out.push_str(&redacted);
            continue;
        }

        // Redact JWTs (three dot-separated base64url segments starting with eyJ)
        if looks_like_jwt(word) || looks_like_api_key(word) {
            out.push_str("[REDACTED]");
            continue;
        }

        out.push_str(word);
    }

    // Truncate excessively long diagnostic strings so raw API bodies are never exposed
    const MAX_LEN: usize = 240;
    if out.chars().count() > MAX_LEN {
        let truncated: String = out.chars().take(MAX_LEN).collect();
        format!("{}...", truncated.trim_end())
    } else {
        out
    }
}

fn redact_kv_word(word: &str) -> Option<String> {
    let lower = word.to_ascii_lowercase();
    const SENSITIVE_KEYS: &[&str] = &[
        "access_token",
        "refresh_token",
        "id_token",
        "session_token",
        "api_key",
        "apikey",
        "authorization",
        "cookie",
        "password",
        "secret",
        "account_id",
        "chatgpt-account-id",
    ];
    for key in SENSITIVE_KEYS {
        for sep in ['=', ':'] {
            let needle = format!("{}{}", key, sep);
            if let Some(pos) = lower.find(&needle) {
                let prefix = &word[..pos + needle.len()];
                return Some(format!("{}[REDACTED]", prefix));
            }
        }
    }
    None
}

fn looks_like_jwt(word: &str) -> bool {
    let cleaned = word.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}'));
    if !cleaned.starts_with("eyJ") || cleaned.len() < 30 {
        return false;
    }
    cleaned.split('.').count() == 3
}

fn looks_like_api_key(word: &str) -> bool {
    let cleaned = word.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}'));
    if cleaned.len() < 20 {
        return false;
    }
    cleaned.starts_with("sk-")
        || cleaned.starts_with("ghp_")
        || cleaned.starts_with("gho_")
        || cleaned.starts_with("AIza")
        || cleaned.starts_with("ya29.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redacts_bearer_jwt_and_api_keys() {
        let raw = "HTTP error Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signature1234567890 sk-proj-1234567890abcdefghij";
        let clean = sanitize_sensitive(raw);
        assert!(!clean.contains("eyJhbGci"));
        assert!(!clean.contains("signature1234567890"));
        assert!(!clean.contains("sk-proj-1234567890"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn test_redacts_kv_secrets_and_truncates_long_body() {
        let raw = format!(
            "Failed access_token=super_secret_value_12345 account_id=acc_987654321 {}",
            "x".repeat(400)
        );
        let clean = sanitize_sensitive(&raw);
        assert!(!clean.contains("super_secret_value_12345"));
        assert!(!clean.contains("acc_987654321"));
        assert!(clean.contains("access_token=[REDACTED]"));
        assert!(clean.contains("account_id=[REDACTED]"));
        assert!(clean.chars().count() <= 243);
    }
}
