use serde_json::{json, Value};

use crate::bridge::media::{self, Media};
use crate::bridge::prompt::{compose, extract_text, Message};
use crate::support::error::{AppError, AppResult};

pub struct MessagesRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    pub max_tokens: u64,
    pub media: Vec<Media>,
}

pub fn parse(body: &Value) -> AppResult<MessagesRequest> {
    let messages = body
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::upstream(String::from("the request carries no messages array")))?;
    let mut system: Option<String> = None;
    if let Some(value) = body.get("system") {
        let text = extract_text(value);
        if !text.trim().is_empty() {
            system = Some(text);
        }
    }
    let mut turns: Vec<Message> = Vec::new();
    let mut media: Vec<Media> = Vec::new();
    for entry in messages {
        let role = entry.get("role").and_then(Value::as_str).unwrap_or("user");
        let content = entry.get("content").unwrap_or(&Value::Null);
        let text = extract_text(content);
        let found = media::collect(content);
        if !found.is_empty() {
            media = found;
        }
        turns.push(Message {
            role: if role == "assistant" {
                "assistant"
            } else {
                "user"
            }
            .to_string(),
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
    let max_tokens = body
        .get("max_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(4096);
    Ok(MessagesRequest {
        model,
        prompt,
        stream,
        max_tokens,
        media,
    })
}

pub fn message(
    id: &str,
    model: &str,
    text: &str,
    reasoning: &str,
    max_tokens: u64,
    input_tokens: u64,
    output_tokens: u64,
) -> Value {
    json!({
        "id": id,
        "type": "message",
        "role": "assistant",
        "model": model,
        "content": content_blocks(text, reasoning),
        "stop_reason": "end_turn",
        "stop_sequence": Value::Null,
        "usage": {
            "input_tokens": input_tokens,
            "output_tokens": output_tokens,
            "max_tokens": max_tokens
        }
    })
}

fn content_blocks(text: &str, reasoning: &str) -> Value {
    let mut blocks: Vec<Value> = Vec::new();
    if !reasoning.is_empty() {
        blocks.push(json!({ "type": "thinking", "thinking": reasoning, "signature": "" }));
    }
    blocks.push(json!({ "type": "text", "text": text }));
    Value::Array(blocks)
}

pub fn message_start(id: &str, model: &str, max_tokens: u64, input_tokens: u64) -> Value {
    json!({
        "type": "message_start",
        "message": {
            "id": id,
            "type": "message",
            "role": "assistant",
            "model": model,
            "content": [],
            "stop_reason": Value::Null,
            "stop_sequence": Value::Null,
            "usage": {
                "input_tokens": input_tokens,
                "output_tokens": 0,
                "max_tokens": max_tokens
            }
        }
    })
}

pub fn content_block_start() -> Value {
    json!({
        "type": "content_block_start",
        "index": 0,
        "content_block": { "type": "text", "text": "" }
    })
}

pub fn content_block_delta(text: &str) -> Value {
    json!({
        "type": "content_block_delta",
        "index": 0,
        "delta": { "type": "text_delta", "text": text }
    })
}

pub fn content_block_stop() -> Value {
    json!({ "type": "content_block_stop", "index": 0 })
}

pub fn message_delta(output_tokens: u64) -> Value {
    json!({
        "type": "message_delta",
        "delta": { "stop_reason": "end_turn", "stop_sequence": Value::Null },
        "usage": { "output_tokens": output_tokens }
    })
}

pub fn message_stop() -> Value {
    json!({ "type": "message_stop" })
}

pub fn error_event(message: &str) -> Value {
    json!({
        "type": "error",
        "error": { "type": "api_error", "message": message }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_field_is_read_from_a_block_list() {
        let body = json!({
            "model": "today-auto",
            "system": [{ "type": "text", "text": "be brief" }],
            "messages": [{ "role": "user", "content": "hi" }]
        });
        let request = parse(&body).unwrap();
        assert!(request.prompt.starts_with("System: be brief"));
    }

    #[test]
    fn a_tool_result_turn_is_flattened_into_text() {
        let body = json!({
            "messages": [{
                "role": "user",
                "content": [{ "type": "tool_result", "content": "done" }]
            }]
        });
        assert_eq!(parse(&body).unwrap().prompt, "done");
    }

    #[test]
    fn the_message_shape_follows_the_anthropic_contract() {
        let value = message("msg_1", "today-auto", "hello", "", 1024, 5, 1);
        assert_eq!(value["type"], "message");
        assert_eq!(value["content"][0]["text"], "hello");
        assert_eq!(value["usage"]["input_tokens"], 5);
        assert_eq!(value["stop_reason"], "end_turn");
        assert!(!value["usage"]["max_tokens"].is_null());
    }

    #[test]
    fn the_stream_events_carry_their_own_type() {
        assert_eq!(content_block_delta("a")["type"], "content_block_delta");
        assert_eq!(content_block_start()["content_block"]["type"], "text");
        assert_eq!(message_delta(5)["delta"]["stop_reason"], "end_turn");
        assert_eq!(message_delta(5)["usage"]["output_tokens"], 5);
    }
}
