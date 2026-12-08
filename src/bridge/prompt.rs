use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Message {
    pub role: String,
    pub text: String,
}

pub fn extract_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => {
            let mut parts = Vec::new();
            for block in blocks {
                let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
                match kind {
                    "text" | "input_text" | "output_text" => {
                        if let Some(text) = block.get("text").and_then(Value::as_str) {
                            parts.push(text.to_string());
                        }
                    }
                    "tool_result" => {
                        let inner = block.get("content").cloned().unwrap_or(Value::Null);
                        let text = extract_text(&inner);
                        if !text.is_empty() {
                            parts.push(text);
                        }
                    }
                    "image" | "image_url" | "input_image" => {
                        parts.push(String::from("[image omitted]"));
                    }
                    _ => {
                        if let Some(text) = block.get("text").and_then(Value::as_str) {
                            parts.push(text.to_string());
                        }
                    }
                }
            }
            parts.join("\n")
        }
        Value::Object(map) => map
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

pub fn compose(system: Option<&str>, messages: &[Message]) -> String {
    if messages.len() == 1
        && messages[0].role == "user"
        && system.map(|item| item.trim().is_empty()).unwrap_or(true)
    {
        return messages[0].text.clone();
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(system) = system {
        let text = system.trim();
        if !text.is_empty() {
            parts.push(format!("System: {}", text));
        }
    }
    for message in messages {
        let text = message.text.trim();
        if text.is_empty() {
            continue;
        }
        let label = match message.role.as_str() {
            "assistant" => "Assistant",
            "system" => "System",
            _ => "User",
        };
        parts.push(format!("{}: {}", label, text));
    }
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_plain_string_content_is_read_as_it_is() {
        assert_eq!(extract_text(&json!("hello")), "hello");
    }

    #[test]
    fn a_text_block_list_is_joined() {
        let content = json!([{ "type": "text", "text": "one" }, { "type": "text", "text": "two" }]);
        assert_eq!(extract_text(&content), "one\ntwo");
    }

    #[test]
    fn a_tool_result_block_keeps_its_text() {
        let content = json!([{ "type": "tool_result", "content": "the alarm is set" }]);
        assert_eq!(extract_text(&content), "the alarm is set");
    }

    #[test]
    fn an_image_block_is_replaced_with_a_note() {
        let content = json!([{ "type": "image_url", "image_url": { "url": "http://x" } }]);
        assert_eq!(extract_text(&content), "[image omitted]");
    }

    #[test]
    fn a_single_user_message_is_passed_through() {
        let messages = vec![Message {
            role: String::from("user"),
            text: String::from("hi"),
        }];
        assert_eq!(compose(None, &messages), "hi");
    }

    #[test]
    fn a_system_prompt_and_transcript_are_labelled() {
        let messages = vec![
            Message {
                role: String::from("user"),
                text: String::from("hi"),
            },
            Message {
                role: String::from("assistant"),
                text: String::from("hello"),
            },
            Message {
                role: String::from("user"),
                text: String::from("again"),
            },
        ];
        let prompt = compose(Some("be brief"), &messages);
        assert!(prompt.starts_with("System: be brief"));
        assert!(prompt.contains("Assistant: hello"));
        assert!(prompt.ends_with("User: again"));
    }
}
