
use serde_json::{json, Value};
use uuid::Uuid;

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

pub struct Turn {
    pub conversation_id: String,
    pub client_message_id: String,
    pub thread_id: String,
    pub user_message_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct CanonicalMessage {
    pub id: String,
    pub role: String,
    pub state: String,
    pub is_final: bool,
    pub client_message_id: String,
    pub origin_client_message_id: String,
    pub parts: Vec<String>,
}

impl CanonicalMessage {
    pub fn from_value(value: &Value) -> CanonicalMessage {
        let mut parts = Vec::new();
        if let Some(list) = value.pointer("/body/parts").and_then(Value::as_array) {
            for part in list {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    parts.push(text.to_string());
                }
            }
        }
        CanonicalMessage {
            id: string_at(value, "id"),
            role: string_at(value, "role"),
            state: string_at(value, "state"),
            is_final: value.get("isFinal").and_then(Value::as_bool).unwrap_or(false),
            client_message_id: string_at(value, "clientMessageId"),
            origin_client_message_id: string_at(value, "originClientMessageId"),
            parts,
        }
    }

    pub fn text(&self) -> String {
        self.parts.join("")
    }

    pub fn is_complete(&self) -> bool {
        self.is_final || matches!(self.state.as_str(), "completed" | "interrupted" | "failed")
    }
}

fn string_at(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

impl Client {
    pub async fn send(&self, account: &Account, text: &str, conversation_id: Option<&str>) -> AppResult<Turn> {
        let client_message_id = Uuid::new_v4().to_string();
        let part_id = Uuid::new_v4().to_string();
        let mut body = json!({
            "body": { "parts": [ { "id": part_id, "type": "text", "text": text } ] },
            "clientMessageId": client_message_id,
        });
        let conversation = conversation_id.unwrap_or("main").to_string();
        if conversation.is_empty() || conversation == "main" {
            body["isMainChat"] = json!(true);
        } else {
            body["isMainChat"] = json!(false);
            body["conversationId"] = json!(conversation);
        }
        let (status, value) = self.post(account, "/v1/messages", body).await?;
        if status >= 400 {
            if status == 429 {
                account.cool_down(600);
            }
            return Err(AppError::upstream(format!(
                "the chat api refused the turn with status {} and {}",
                status,
                crate::today::client::describe(&value)
            )));
        }
        let data = unwrap_data(&value);
        let mut turn = Turn {
            conversation_id: conversation,
            client_message_id: client_message_id.clone(),
            thread_id: string_at(data, "threadId"),
            user_message_id: string_at(data, "messageId"),
        };
        if let Some(message) = data.get("canonicalMessage") {
            let parsed = CanonicalMessage::from_value(message);
            let inner_thread = string_at(message, "threadId");
            if !inner_thread.is_empty() {
                turn.thread_id = inner_thread;
            }
            if !parsed.id.is_empty() {
                turn.user_message_id = parsed.id;
            }
            let inner = string_at(message, "conversationId");
            if !inner.is_empty() && inner != "main" {
                turn.conversation_id = inner;
            }
        }
        Ok(turn)
    }

    pub async fn history(&self, account: &Account, conversation_id: &str, limit: usize) -> AppResult<Vec<CanonicalMessage>> {
        let value = self
            .get(
                account,
                "/v1/conversations/messages",
                &[
                    ("conversationId", conversation_id.to_string()),
                    ("limit", limit.to_string()),
                ],
            )
            .await?;
        let data = unwrap_data(&value);
        let list = data
            .get("items")
            .and_then(Value::as_array)
            .or_else(|| value.get("items").and_then(Value::as_array));
        let mut out = Vec::new();
        if let Some(items) = list {
            for item in items {
                out.push(CanonicalMessage::from_value(item));
            }
        }
        Ok(out)
    }

}

pub fn pick_reply(items: &[CanonicalMessage], turn: &Turn) -> Option<CanonicalMessage> {
    let mut fallback: Option<CanonicalMessage> = None;
    for item in items {
        if item.role != "assistant" {
            continue;
        }
        if !item.origin_client_message_id.is_empty() && item.origin_client_message_id == turn.client_message_id {
            return Some(item.clone());
        }
        if !item.client_message_id.is_empty() && item.client_message_id == turn.client_message_id {
            return Some(item.clone());
        }
        if item.origin_client_message_id.is_empty() && !item.text().is_empty() {
            fallback = Some(item.clone());
        }
    }
    fallback
}

pub fn common_prefix(left: &str, right: &str) -> usize {
    let mut count = 0;
    for (a, b) in left.chars().zip(right.chars()) {
        if a != b {
            break;
        }
        count += a.len_utf8();
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_is_matched_by_the_origin_client_message_id() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::new(),
        };
        let items = vec![
            CanonicalMessage {
                role: String::from("user"),
                ..Default::default()
            },
            CanonicalMessage {
                role: String::from("assistant"),
                origin_client_message_id: String::from("abc"),
                parts: vec![String::from("hello")],
                ..Default::default()
            },
        ];
        assert_eq!(pick_reply(&items, &turn).unwrap().text(), "hello");
    }

    #[test]
    fn a_reply_without_ownership_falls_back_to_the_last_assistant_text() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::new(),
        };
        let items = vec![CanonicalMessage {
            role: String::from("assistant"),
            parts: vec![String::from("older")],
            ..Default::default()
        }];
        assert_eq!(pick_reply(&items, &turn).unwrap().text(), "older");
    }

    #[test]
    fn the_common_prefix_counts_whole_characters() {
        assert_eq!(common_prefix("hello", "help me"), 3);
        assert_eq!(common_prefix("é", "è"), 0);
        assert_eq!(common_prefix("same", "same"), 4);
    }

    #[test]
    fn a_completed_state_marks_the_message_as_done() {
        let message = CanonicalMessage {
            state: String::from("completed"),
            ..Default::default()
        };
        assert!(message.is_complete());
    }
}
