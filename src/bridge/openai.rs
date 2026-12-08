use serde_json::{json, Value};

use crate::bridge::media::{self, Media};
use crate::bridge::prompt::{compose, extract_text, Message};
use crate::support::error::{AppError, AppResult};

pub struct ChatRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    pub media: Vec<Media>,
    pub include_usage: bool,
}

pub fn parse(body: &Value) -> AppResult<ChatRequest> {
    let messages = body
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::upstream(String::from("the request carries no messages array")))?;
    let mut system: Option<String> = None;
    let mut turns: Vec<Message> = Vec::new();
    let mut media: Vec<Media> = Vec::new();
    for entry in messages {
        let role = entry.get("role").and_then(Value::as_str).unwrap_or("user");
        let content = entry.get("content").unwrap_or(&Value::Null);
        let text = extract_text(content);
        if role == "system" || role == "developer" {
            match &mut system {
                Some(existing) => {
                    existing.push('\n');
                    existing.push_str(&text);
                }
                None => system = Some(text),
            }
            continue;
        }
        let role = match role {
            "assistant" => "assistant",
            "tool" | "function" => "user",
            _ => "user",
        };
        let found = media::collect(content);
        if !found.is_empty() {
            media = found;
        }
        turns.push(Message {
            role: role.to_string(),
            text,
        });
    }
    if turns.is_empty() {
        return Err(AppError::upstream(String::from(
            "the request carries no user message",
        )));
    }
    let prompt = compose(system.as_deref(), &turns);
    if prompt.trim().is_empty() {
        return Err(AppError::upstream(String::from(
            "the request composes an empty prompt",
        )));
    }
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("today-auto")
        .to_string();
    let stream = body.get("stream").and_then(Value::as_bool).unwrap_or(false);
    let include_usage = body
        .pointer("/stream_options/include_usage")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(ChatRequest {
        model,
        prompt,
        stream,
        media,
        include_usage,
    })
}

pub fn completion(
    id: &str,
    model: &str,
    text: &str,
    reasoning: &str,
    prompt_tokens: u64,
    completion_tokens: u64,
) -> Value {
    let mut message = json!({ "role": "assistant", "content": text });
    if !reasoning.is_empty() {
        message["reasoning_content"] = json!(reasoning);
    }
    json!({
        "id": id,
        "object": "chat.completion",
        "created": crate::admin::keys::now_secs(),
        "model": model,
        "choices": [{
            "index": 0,
            "message": message,
            "finish_reason": "stop"
        }],
        "usage": {
            "prompt_tokens": prompt_tokens,
            "completion_tokens": completion_tokens,
            "total_tokens": prompt_tokens + completion_tokens
        }
    })
}

pub fn reasoning_chunk(id: &str, model: &str, delta: &str) -> Value {
    json!({
        "id": id,
        "object": "chat.completion.chunk",
        "created": crate::admin::keys::now_secs(),
        "model": model,
        "choices": [
            {
                "index": 0,
                "delta": { "reasoning_content": delta },
                "finish_reason": Value::Null
            }
        ]
    })
}

pub fn usage_chunk(id: &str, model: &str, prompt_tokens: u64, completion_tokens: u64) -> Value {
    json!({
        "id": id,
        "object": "chat.completion.chunk",
        "created": crate::admin::keys::now_secs(),
        "model": model,
        "choices": [],
        "usage": {
            "prompt_tokens": prompt_tokens,
            "completion_tokens": completion_tokens,
            "total_tokens": prompt_tokens + completion_tokens
        }
    })
}

pub fn chunk(id: &str, model: &str, delta: &str, finish: Option<&str>) -> Value {
    json!({
        "id": id,
        "object": "chat.completion.chunk",
        "created": crate::admin::keys::now_secs(),
        "model": model,
        "choices": [{
            "index": 0,
            "delta": if delta.is_empty() { json!({}) } else { json!({ "content": delta }) },
            "finish_reason": finish
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_message_is_kept_separate_from_the_transcript() {
        let body = json!({
            "model": "today-auto",
            "messages": [
                { "role": "system", "content": "be brief" },
                { "role": "user", "content": "hi" }
            ]
        });
        let request = parse(&body).unwrap();
        assert!(request.prompt.starts_with("System: be brief"));
        assert!(request.prompt.ends_with("User: hi"));
        assert!(!request.stream);
    }

    #[test]
    fn a_request_without_messages_is_refused() {
        let body = json!({ "model": "today-auto" });
        assert!(parse(&body).is_err());
    }

    #[test]
    fn the_stream_flag_is_read_from_the_body() {
        let body = json!({
            "stream": true,
            "messages": [{ "role": "user", "content": "hi" }]
        });
        assert!(parse(&body).unwrap().stream);
    }

    #[test]
    fn a_completion_body_has_one_choice() {
        let value = completion("chatcmpl-1", "today-auto", "hello", "", 3, 2);
        assert_eq!(value["object"], "chat.completion");
        assert_eq!(value["choices"][0]["message"]["content"], "hello");
        assert_eq!(value["usage"]["total_tokens"], 5);
    }

    #[test]
    fn a_stream_chunk_carries_the_delta() {
        let value = chunk("chatcmpl-1", "today-auto", "hel", None);
        assert_eq!(value["object"], "chat.completion.chunk");
        assert_eq!(value["choices"][0]["delta"]["content"], "hel");
        assert!(value["choices"][0]["finish_reason"].is_null());
    }
}
