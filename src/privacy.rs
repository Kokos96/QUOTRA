/// Centralized redaction and sanitization for error messages, logs, and crash reports.
/// Ensures access tokens, JWTs, API keys, cookies, and long raw API bodies never leak.
pub fn sanitize_sensitive(input: &str) -> String {
    let mut sanitized_lines = Vec::new();
    for line in input.lines() {
        sanitized_lines.push(sanitize_line(line));
    }
    let out = if sanitized_lines.is_empty() {
        String::new()
    } else {
        sanitized_lines.join(" ")
    };

    // Truncate excessively long diagnostic strings so raw API bodies are never exposed
    const MAX_LEN: usize = 240;
    if out.chars().count() > MAX_LEN {
        let truncated: String = out.chars().take(MAX_LEN).collect();
        format!("{}...", truncated.trim_end())
    } else {
        out
    }
}

fn sanitize_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len().min(256));
    let mut tokens = line.split_whitespace().peekable();

    while let Some(word) = tokens.next() {
        if !out.is_empty() {
            out.push(' ');
        }
        let lower = word.to_ascii_lowercase();

        // Redact entire Cookie / Set-Cookie header value through end of line
        if lower == "cookie:" || lower == "set-cookie:" {
            out.push_str(word);
            if tokens.next().is_some() {
                out.push_str(" [REDACTED]");
                // Consume remaining cookie pairs on this line
                for _ in tokens.by_ref() {}
            }
            continue;
        }

        // Redact "Authorization: Bearer <token>" or "Authorization: Basic <token>" or "Authorization: <val>"
        if lower == "authorization:" {
            out.push_str(word);
            if let Some(next_word) = tokens.next() {
                let next_lower = next_word.to_ascii_lowercase();
                if next_lower == "bearer" || next_lower == "basic" {
                    out.push(' ');
                    out.push_str(next_word);
                    if tokens.next().is_some() {
                        out.push_str(" [REDACTED]");
                    }
                } else {
                    out.push_str(" [REDACTED]");
                }
            }
            continue;
        }

        // Redact standalone "Bearer <token>", "Basic <token>", or "x-api-key: <val>"
        if lower == "bearer" || lower == "basic" || lower == "x-api-key:" {
            out.push_str(word);
            if tokens.next().is_some() {
                out.push_str(" [REDACTED]");
            }
            continue;
        }

        // Redact JSON-style `"access_token": "value"` where value is in the next whitespace token
        if is_sensitive_json_key_token(&lower) {
            out.push_str(word);
            if let Some(val_tok) = tokens.next() {
                let suffix = if val_tok.ends_with('}') {
                    "}"
                } else if val_tok.ends_with(',') {
                    ","
                } else {
                    ""
                };
                out.push_str(" \"[REDACTED]\"");
                out.push_str(suffix);
            }
            continue;
        }

        // Redact key=value or key:value pairs for sensitive keys
        if let Some(redacted) = redact_kv_word(word) {
            out.push_str(&redacted);
            continue;
        }

        // Redact JWTs and API key prefixes
        if looks_like_jwt(word) || looks_like_api_key(word) {
            out.push_str("[REDACTED]");
            continue;
        }

        out.push_str(word);
    }

    out
}

const SENSITIVE_KEYS: &[&str] = &[
    "access_token",
    "refresh_token",
    "id_token",
    "session_token",
    "x-api-key",
    "api_key",
    "apikey",
    "authorization",
    "cookie",
    "password",
    "secret",
    "account_id",
    "chatgpt-account-id",
    "token",
];

fn is_sensitive_json_key_token(lower_word: &str) -> bool {
    if !lower_word.ends_with(':') {
        return false;
    }
    let key = lower_word
        .trim_end_matches(':')
        .trim_matches(|c: char| matches!(c, '"' | '\'' | '{' | ',' | '('));
    SENSITIVE_KEYS.contains(&key)
}

fn redact_kv_word(word: &str) -> Option<String> {
    let lower = word.to_ascii_lowercase();
    for key in SENSITIVE_KEYS {
        for sep in ['=', ':'] {
            let needle = format!("{}{}", key, sep);
            if let Some(pos) = lower.find(&needle) {
                // Avoid false positives like "tokenizer:" by ensuring key starts at token/quote boundary
                if pos > 0 {
                    let prev = lower.as_bytes()[pos - 1] as char;
                    if prev.is_ascii_alphanumeric() || prev == '_' || prev == '-' {
                        continue;
                    }
                }
                let prefix = &word[..pos + needle.len()];
                return Some(format!("{}[REDACTED]", prefix));
            }
        }
    }
    None
}

fn looks_like_jwt(word: &str) -> bool {
    let cleaned =
        word.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}'));
    if !cleaned.starts_with("eyJ") || cleaned.len() < 30 {
        return false;
    }
    cleaned.split('.').count() == 3
}

fn looks_like_api_key(word: &str) -> bool {
    let cleaned =
        word.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '{' | '}'));
    if cleaned.len() < 20 {
        return false;
    }
    cleaned.starts_with("sk-")
        || cleaned.starts_with("ghp_")
        || cleaned.starts_with("gho_")
        || cleaned.starts_with("github_pat_")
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

    #[test]
    fn test_redacts_opaque_bearer_basic_cookies_json_and_github_pat() {
        let s1 = sanitize_sensitive("Authorization: Bearer opaque_token_12345 failed");
        assert!(!s1.contains("opaque_token_12345"));
        assert!(s1.contains("Authorization: Bearer [REDACTED]"));

        let s2 = sanitize_sensitive("Authorization: Basic dXNlcjpwYXNzMTIzNA==");
        assert!(!s2.contains("dXNlcjpwYXNzMTIzNA=="));
        assert!(s2.contains("Authorization: Basic [REDACTED]"));

        let s3 = sanitize_sensitive("Cookie: a=1; session=secret123; sid=xyz999");
        assert!(!s3.contains("secret123"));
        assert!(!s3.contains("xyz999"));
        assert!(s3.contains("Cookie: [REDACTED]"));

        let s4 = sanitize_sensitive(r#"{"access_token": "super_secret_123", "ok": true}"#);
        assert!(!s4.contains("super_secret_123"));
        assert!(s4.contains("[REDACTED]"));

        let s5 = sanitize_sensitive(
            "x-api-key: key_987654321 github_pat_11AAAAAA0000000000000000 token=abc123xyz",
        );
        assert!(!s5.contains("key_987654321"));
        assert!(!s5.contains("github_pat_11AAAAAA"));
        assert!(!s5.contains("abc123xyz"));
    }
}
