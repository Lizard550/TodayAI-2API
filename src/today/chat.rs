
use serde_json::{json, Value};
use uuid::Uuid;

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

pub struct Turn {
    pub conversation_id: String,
    pub client_message_id: String,
    pub thread_id: String,
    pub user_message_id: String,
    pub initial: Option<CanonicalMessage>,
}

#[derive(Debug, Clone, Default)]
pub struct CanonicalMessage {
    pub id: String,
    pub role: String,
    pub state: String,
    pub is_final: bool,
    pub client_message_id: String,
    pub origin_client_message_id: String,
    pub reply_to: String,
    pub created_at: i64,
    pub parts: Vec<String>,
    pub reasoning: Vec<String>,
}

impl CanonicalMessage {
    pub fn from_value(value: &Value) -> CanonicalMessage {
        let mut parts = Vec::new();
        let mut reasoning = Vec::new();
        for pointer in ["/body/parts", "/parts", "/body/content", "/content"] {
            if let Some(list) = value.pointer(pointer).and_then(Value::as_array) {
                for part in list {
                    if let Some(text) = part.as_str() {
                        if !text.is_empty() {
                            parts.push(text.to_string());
                        }
                        continue;
                    }
                    let kind = part
                        .get("messageType")
                        .or_else(|| part.get("type"))
                        .and_then(Value::as_str)
                        .unwrap_or("text")
                        .to_lowercase();
                    let mut text = String::new();
                    for key in ["text", "content", "value", "markdown"] {
                        if let Some(found) = part.get(key).and_then(Value::as_str) {
                            text = found.to_string();
                            break;
                        }
                        if let Some(found) = part.pointer(&format!("/{}/text", key)).and_then(Value::as_str) {
                            text = found.to_string();
                            break;
                        }
                    }
                    if text.is_empty() {
                        continue;
                    }
                    if kind.contains("reason") || kind.contains("think") {
                        reasoning.push(text);
                    } else {
                        parts.push(text);
                    }
                }
            }
        }
        if parts.is_empty() && reasoning.is_empty() {
            for pointer in ["/body/text", "/body/markdown", "/text", "/markdown"] {
                if let Some(text) = value.pointer(pointer).and_then(Value::as_str) {
                    if !text.is_empty() {
                        parts.push(text.to_string());
                        break;
                    }
                }
            }
        }
        CanonicalMessage {
            id: string_at(value, "id"),
            role: string_at(value, "role"),
            state: string_at(value, "state"),
            is_final: value.get("isFinal").and_then(Value::as_bool).unwrap_or(false),
            client_message_id: string_at(value, "clientMessageId"),
            origin_client_message_id: pick(
                value,
                &["originClientMessageId", "clientMessageId", "replyToClientMessageId"],
            ),
            reply_to: pick(value, &["replyTo", "replyToMessageId", "parentMessageId"]),
            created_at: stamp(value),
            parts,
            reasoning,
        }
    }

    pub fn text(&self) -> String {
        self.parts.join("")
    }

    pub fn reasoning_text(&self) -> String {
        self.reasoning.join("")
    }

    pub fn is_complete(&self) -> bool {
        if self.is_final {
            return true;
        }
        let state = self.state.to_lowercase();
        state.contains("complete") || state.contains("interrupt") || state.contains("fail") || state == "done"
    }
}

fn string_at(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn stamp(value: &Value) -> i64 {
    for key in ["createdAt", "created_at", "updatedAt", "updated_at", "timestamp", "sentAt"] {
        if let Some(number) = value.get(key).and_then(Value::as_i64) {
            return if number > 100_000_000_000 { number / 1000 } else { number };
        }
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            if let Ok(parsed) = text.parse::<i64>() {
                return if parsed > 100_000_000_000 { parsed / 1000 } else { parsed };
            }
            if let Some(parsed) = civil_seconds(text) {
                return parsed;
            }
        }
    }
    0
}

fn civil_seconds(text: &str) -> Option<i64> {
    if text.len() < 19 {
        return None;
    }
    let year: i64 = text.get(0..4)?.parse().ok()?;
    let month: i64 = text.get(5..7)?.parse().ok()?;
    let day: i64 = text.get(8..10)?.parse().ok()?;
    let hour: i64 = text.get(11..13)?.parse().ok()?;
    let minute: i64 = text.get(14..16)?.parse().ok()?;
    let second: i64 = text.get(17..19)?.parse().ok()?;
    let adjusted = if month <= 2 { month + 9 } else { month - 3 };
    let shifted = year - if month <= 2 { 1 } else { 0 };
    let era = shifted / 400;
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * adjusted + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn is_assistant(role: &str) -> bool {
    let role = role.to_lowercase();
    role.contains("assist") || role.contains("model") || role == "ai"
}

fn first_message(value: &Value, data: &Value) -> Option<CanonicalMessage> {
    let holder = data
        .get("canonicalMessage")
        .or_else(|| value.get("canonicalMessage"))
        .or_else(|| data.get("message"))
        .or_else(|| value.get("message"))?;
    let message = CanonicalMessage::from_value(holder);
    if message.text().is_empty() && message.id.is_empty() {
        return None;
    }
    Some(message)
}

fn pick(value: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(text) = value.get(*key).and_then(Value::as_str) {
            if !text.is_empty() {
                return text.to_string();
            }
        }
        if let Some(text) = value.pointer(&format!("/meta/{}", key)).and_then(Value::as_str) {
            if !text.is_empty() {
                return text.to_string();
            }
        }
    }
    String::new()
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
        let real_id = pick(data, &["conversationId", "conversation_id", "threadId"]);
        let mut turn = Turn {
            conversation_id: if real_id.is_empty() { conversation } else { real_id },
            client_message_id: client_message_id.clone(),
            thread_id: string_at(data, "threadId"),
            user_message_id: string_at(data, "messageId"),
            initial: first_message(&value, &data),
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
            .or_else(|| data.get("messages").and_then(Value::as_array))
            .or_else(|| value.get("items").and_then(Value::as_array))
            .or_else(|| value.get("messages").and_then(Value::as_array))
            .or_else(|| data.as_array())
            .or_else(|| value.as_array());
        let mut out = Vec::new();
        if let Some(items) = list {
            for item in items {
                out.push(CanonicalMessage::from_value(item));
            }
        }
        Ok(out)
    }

}

#[allow(dead_code)]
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
        if !item.reply_to.is_empty()
            && (!turn.user_message_id.is_empty() && item.reply_to == turn.user_message_id)
        {
            return Some(item.clone());
        }
        if item.origin_client_message_id.is_empty() && item.reply_to.is_empty() && !item.text().is_empty() {
            fallback = Some(item.clone());
        }
    }
    fallback
}

fn owns_turn(item: &CanonicalMessage, turn: &Turn) -> bool {
    (!item.origin_client_message_id.is_empty()
        && item.origin_client_message_id == turn.client_message_id)
        || (!item.client_message_id.is_empty() && item.client_message_id == turn.client_message_id)
        || (!item.reply_to.is_empty()
            && !turn.user_message_id.is_empty()
            && item.reply_to == turn.user_message_id)
}

pub fn pick_answer(
    items: &[CanonicalMessage],
    turn: &Turn,
    seen: &[String],
) -> Option<CanonicalMessage> {
    choose(items, turn, seen, true)
}

pub fn pick_latest(
    items: &[CanonicalMessage],
    turn: &Turn,
    seen: &[String],
) -> Option<CanonicalMessage> {
    choose(items, turn, seen, false)
}

fn choose(
    items: &[CanonicalMessage],
    turn: &Turn,
    seen: &[String],
    strict: bool,
) -> Option<CanonicalMessage> {
    if items.is_empty() {
        return None;
    }
    let total = items.len();
    let newest = items[0].created_at;
    let oldest = items[total - 1].created_at;
    let descending = newest > 0 && oldest > 0 && newest > oldest;
    let step = |index: usize| -> usize {
        if descending {
            total - 1 - index
        } else {
            index
        }
    };
    let anchor = items.iter().position(|item| {
        (!item.client_message_id.is_empty() && item.client_message_id == turn.client_message_id)
            || (!turn.user_message_id.is_empty() && item.id == turn.user_message_id)
    });
    let anchor_step = anchor.map(step);

    let mut best: Option<(i64, i64, i64, CanonicalMessage)> = None;
    for (index, item) in items.iter().enumerate() {
        if !is_assistant(&item.role) || item.text().is_empty() {
            continue;
        }
        let owns = owns_turn(item, turn);
        if !owns && !item.id.is_empty() && seen.iter().any(|id| id == &item.id) {
            continue;
        }
        let after_anchor = match anchor_step {
            Some(value) => step(index) > value,
            None => true,
        };
        let rank = if owns {
            3
        } else if after_anchor && !strict {
            2
        } else if !strict {
            1
        } else {
            continue;
        };
        let position = step(index) as i64;
        let candidate = (rank, item.created_at, position, item.clone());
        let better = match best.as_ref() {
            None => true,
            Some(current) => (candidate.0, candidate.1, candidate.2) > (current.0, current.1, current.2),
        };
        if better {
            best = Some(candidate);
        }
    }
    best.map(|item| item.3)
}

pub fn is_echo(text: &str, prompt: &str) -> bool {
    let left: String = text.split_whitespace().collect::<Vec<&str>>().join(" ").to_lowercase();
    let right: String = prompt.split_whitespace().collect::<Vec<&str>>().join(" ").to_lowercase();
    if left.is_empty() || right.is_empty() {
        return false;
    }
    left == right || (left.len() * 4 >= right.len() * 3 && right.contains(&left))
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
            initial: None,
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
            initial: None,
        };
        let items = vec![CanonicalMessage {
            role: String::from("assistant"),
            parts: vec![String::from("older")],
            ..Default::default()
        }];
        assert_eq!(pick_reply(&items, &turn).unwrap().text(), "older");
    }

    #[test]
    fn a_reply_that_points_at_the_sent_message_is_matched() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::from("msg-99"),
            initial: None,
        };
        let items = vec![CanonicalMessage {
            id: String::from("m2"),
            role: String::from("assistant"),
            reply_to: String::from("msg-99"),
            parts: vec![String::from("15*17 is 255")],
            ..Default::default()
        }];
        assert_eq!(pick_reply(&items, &turn).unwrap().text(), "15*17 is 255");
    }

    #[test]
    fn the_newest_answer_wins_over_an_older_one() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::new(),
            initial: None,
        };
        let items = vec![
            CanonicalMessage {
                id: String::from("old"),
                role: String::from("assistant"),
                created_at: 1_796_610_000,
                parts: vec![String::from("old answer about guitars")],
                ..Default::default()
            },
            CanonicalMessage {
                id: String::from("new"),
                role: String::from("assistant"),
                created_at: 1_796_619_000,
                parts: vec![String::from("prabowo pada 1980 masuk akabri")],
                ..Default::default()
            },
        ];
        assert_eq!(
            pick_latest(&items, &turn, &[]).unwrap().text(),
            "prabowo pada 1980 masuk akabri"
        );
    }

    #[test]
    fn an_answer_that_owns_the_turn_beats_a_newer_stray() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::new(),
            initial: None,
        };
        let items = vec![
            CanonicalMessage {
                id: String::from("mine"),
                role: String::from("assistant"),
                origin_client_message_id: String::from("abc"),
                created_at: 1_796_610_000,
                parts: vec![String::from("the matched answer")],
                ..Default::default()
            },
            CanonicalMessage {
                id: String::from("stray"),
                role: String::from("assistant"),
                created_at: 1_796_619_000,
                parts: vec![String::from("some newer stray text")],
                ..Default::default()
            },
        ];
        assert_eq!(
            pick_answer(&items, &turn, &[]).unwrap().text(),
            "the matched answer"
        );
    }

    #[test]
    fn a_brand_new_assistant_message_wins_even_without_ids() {
        let turn = Turn {
            conversation_id: String::from("main"),
            client_message_id: String::from("abc"),
            thread_id: String::new(),
            user_message_id: String::new(),
            initial: None,
        };
        let seen = vec![String::from("old-1")];
        let items = vec![
            CanonicalMessage {
                id: String::from("old-1"),
                role: String::from("assistant"),
                parts: vec![String::from("previous answer")],
                ..Default::default()
            },
            CanonicalMessage {
                id: String::from("new-9"),
                role: String::from("assistant"),
                parts: vec![String::from("255")],
                ..Default::default()
            },
        ];
        assert_eq!(pick_latest(&items, &turn, &seen).unwrap().text(), "255");
        assert!(pick_latest(&items[0..1], &turn, &seen).is_none());
    }

    #[test]
    fn a_message_that_repeats_the_prompt_counts_as_an_echo() {
        assert!(is_echo("ceritakan singkat tentang prabowo", "Ceritakan singkat tentang prabowo."));
        assert!(is_echo("ceritakan singkat tentang prabowo", "ceritakan singkat tentang prabowo tahun 1980"));
        assert!(!is_echo("ceritakan singkat", "ceritakan singkat tentang prabowo tahun 1980"));
        assert!(!is_echo("Prabowo pada 1980 masuk Akabri", "ceritakan singkat tentang prabowo tahun 1980"));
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
