use serde_json::Value;

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

pub struct Pricing {
    pub plan: String,
    pub selected_option: String,
    pub options: Vec<String>,
}

impl Client {
    pub async fn pricing(&self, account: &Account) -> AppResult<Pricing> {
        let value = self.get(account, "/v1/pricing/status", &[]).await?;
        let data = unwrap_data(&value);
        let status = data.get("status").unwrap_or(data);
        let plan = status.get("plan").and_then(Value::as_str).unwrap_or("").to_string();
        let options_block = status.get("modelOptions").cloned().unwrap_or(Value::Null);
        let selected = options_block
            .get("selectedOptionId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut options = Vec::new();
        if let Some(list) = options_block.get("options").and_then(Value::as_array) {
            for item in list {
                if let Some(id) = item.get("id").and_then(Value::as_str) {
                    options.push(id.to_string());
                }
            }
        }
        Ok(Pricing {
            plan,
            selected_option: selected,
            options,
        })
    }

    pub async fn models(&self, account: &Account) -> AppResult<Vec<String>> {
        let value = self.get(account, "/v1/llm/models", &[]).await?;
        let mut out = Vec::new();
        if let Some(list) = value.get("models").and_then(Value::as_array) {
            for item in list {
                if let Some(id) = item.get("modelId").and_then(Value::as_str) {
                    if !id.is_empty() {
                        out.push(id.to_string());
                    }
                }
            }
        }
        Ok(out)
    }

    pub async fn prepare(&self, account: &Account, model: &str) -> AppResult<String> {
        self.token(account).await?;
        self.ensure_model(account, model).await
    }

    pub async fn ensure_model(&self, account: &Account, requested: &str) -> AppResult<String> {
        let want = option_key(requested);
        let pricing = match self.pricing(account).await {
            Ok(pricing) => pricing,
            Err(_) => return Ok(option_key(requested)),
        };
        let selected = option_key(&pricing.selected_option);
        if want.is_empty() || selected == want {
            return Ok(if selected.is_empty() { want } else { selected });
        }
        let mut target = String::new();
        for option in &pricing.options {
            if option_key(option) == want {
                target = option.clone();
                break;
            }
        }
        if target.is_empty() {
            target = format!("model.{}", want);
        }
        let _ = self
            .put(account, "/v1/pricing/model-option", serde_json::json!({ "optionId": target }))
            .await;
        let after = match self.pricing(account).await {
            Ok(after) => option_key(&after.selected_option),
            Err(_) => selected.clone(),
        };
        if after != want {
            return Err(AppError::denied(format!(
                "the account cannot use model {} because the plan does not offer it",
                want
            )));
        }
        Ok(after)
    }
}


pub fn option_key(name: &str) -> String {
    let mut key = name.trim().to_lowercase();
    for prefix in ["today-", "model.", "mode."] {
        if let Some(rest) = key.strip_prefix(prefix) {
            key = rest.to_string();
            break;
        }
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_key_drops_every_known_prefix() {
        assert_eq!(option_key("today-deepseek-v4.1-flash"), "deepseek-v4.1-flash");
        assert_eq!(option_key("model.deepseek-v4.1-flash"), "deepseek-v4.1-flash");
        assert_eq!(option_key("mode.balanced"), "balanced");
        assert_eq!(option_key("  Glm-5.3 "), "glm-5.3");
    }
}
