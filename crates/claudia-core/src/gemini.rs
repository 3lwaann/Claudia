//! Gemini through its OpenAI-compatible endpoint. Only used when the user saves a key.

use crate::claude::Turn;
use serde_json::{json, Value};

pub const ENDPOINT: &str = "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions";
pub const DEFAULT_MODEL: &str = "gemini-2.5-flash";

/// The request body: earlier turns, then the question.
pub fn request_body(model: &str, system: &str, history: &[Turn], question: &str) -> Value {
    let mut messages = vec![json!({"role": "system", "content": system})];
    for t in history {
        let role = if t.role == "user" { "user" } else { "assistant" };
        messages.push(json!({"role": role, "content": t.text}));
    }
    messages.push(json!({"role": "user", "content": question}));
    json!({"model": model, "messages": messages})
}

/// The answer text from a chat completion response.
pub fn parse_response(body: &[u8]) -> Result<String, String> {
    let none = || "Gemini gave no answer.".to_string();
    let v: Value = serde_json::from_slice(body).map_err(|_| none())?;
    // Errors come as an object, or as a one-item array.
    let root = v.as_array().and_then(|a| a.first()).unwrap_or(&v);
    if let Some(msg) = root["error"]["message"].as_str() {
        return Err(msg.to_string());
    }
    match root["choices"][0]["message"]["content"].as_str().map(str::trim) {
        Some(t) if !t.is_empty() => Ok(t.to_string()),
        _ => Err(none()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_has_system_history_and_question_in_order() {
        let h = [
            Turn { role: "user".into(), text: "a".into() },
            Turn { role: "assistant".into(), text: "b".into() },
        ];
        let v = request_body("gemini-x", "Be brief.", &h, "c");
        assert_eq!(v["model"], "gemini-x");
        let m = v["messages"].as_array().unwrap();
        let roles: Vec<_> = m.iter().map(|x| x["role"].as_str().unwrap()).collect();
        assert_eq!(roles, ["system", "user", "assistant", "user"]);
        assert_eq!(m[3]["content"], "c");
    }

    #[test]
    fn parse_reads_the_first_choice() {
        let b = br#"{"choices":[{"message":{"content":" Hello "}}]}"#;
        assert_eq!(parse_response(b).unwrap(), "Hello");
    }

    #[test]
    fn parse_shows_the_api_error_message() {
        let b = br#"{"error":{"message":"API key not valid."}}"#;
        assert_eq!(parse_response(b).unwrap_err(), "API key not valid.");
    }

    #[test]
    fn parse_handles_an_error_array_and_junk() {
        let b = br#"[{"error":{"message":"bad key"}}]"#;
        assert_eq!(parse_response(b).unwrap_err(), "bad key");
        assert_eq!(parse_response(b"nope").unwrap_err(), "Gemini gave no answer.");
        assert_eq!(parse_response(br#"{"choices":[]}"#).unwrap_err(), "Gemini gave no answer.");
    }
}
