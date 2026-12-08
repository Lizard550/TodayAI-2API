use serde_json::Value;

use crate::support::error::{AppError, AppResult};
use crate::today::client::{unwrap_data, Account, Client};

pub struct Option {
    pub id: String,
    pub disabled: bool,
}

pub struct Pricing {
    pub plan: String,
    pub selected_option: String,
    pub options: Vec<Option>,
}

impl Client {
    pub async fn pricing(&self, account: &Account) -> AppResult<Pricing> {
        let mut plan = String::new();
        let mut selected = String::new();
        if let Ok(value) = self.get(account, "/v1/pricing/status", &[]).await {
            let data = unwrap_data(&value);
            let status = data.get("status").unwrap_or(data);
            plan = status
                .get("plan")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            selected = status
                .get("modelOptions")
                .and_then(|block| block.get("selectedOptionId"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
        }
        let mut options = Vec::new();
        if let Ok(value) = self.get(account, "/v1/model-services/catalog", &[]).await {
            let data = unwrap_data(&value);
            for group in ["official", "custom"] {
                if let Some(list) = data
                    .get(group)
                    .and_then(|block| block.get("items"))
                    .and_then(Value::as_array)
                {
                    for item in list {
                        let id = item.get("optionId").and_then(Value::as_str).unwrap_or("");
                        if id.is_empty() {
                            continue;
                        }
                        options.push(Option {
                            id: option_key(id),
                            disabled: item
                                .get("disabled")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                        });
                    }
                }
            }
        }
        if selected.is_empty() {
            if let Ok(now) = self.selection(account).await {
                selected = now;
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

    pub async fn selection(&self, account: &Account) -> AppResult<String> {
        let value = self
            .get(account, "/v1/model-services/selection", &[])
            .await?;
        let data = unwrap_data(&value);
        Ok(data
            .get("selection")
            .and_then(|block| block.get("optionId"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string())
    }

    pub async fn prepare(&self, account: &Account, model: &str) -> AppResult<String> {
        self.token(account).await?;
        self.ensure_model(account, model).await
    }

    pub async fn ensure_model(&self, account: &Account, requested: &str) -> AppResult<String> {
        let want = option_key(requested);
        if want.is_empty() {
            return Ok(want);
        }
        if let Ok(pricing) = self.pricing(account).await {
            if let Some(option) = pricing.options.iter().find(|item| item.id == want) {
                if option.disabled {
                    return Err(AppError::denied(format!(
                        "the account cannot use model {} because the plan does not offer it",
                        requested.trim()
                    )));
                }
            }
        }
        let current = option_key(&self.selection(account).await.unwrap_or_default());
        if current == want {
            return Ok(want);
        }
        let _ = self
            .put(
                account,
                "/v1/model-services/selection",
                serde_json::json!({ "optionId": format!("model.{}", want) }),
            )
            .await;
        let after = option_key(&self.selection(account).await.unwrap_or_default());
        if after != want {
            return Err(AppError::denied(format!(
                "the account cannot use model {} because the plan does not offer it",
                requested.trim()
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
        assert_eq!(
            option_key("today-deepseek-v4.1-flash"),
            "deepseek-v4.1-flash"
        );
        assert_eq!(
            option_key("model.deepseek-v4.1-flash"),
            "deepseek-v4.1-flash"
        );
        assert_eq!(option_key("mode.balanced"), "balanced");
        assert_eq!(option_key("  Glm-5.3 "), "glm-5.3");
    }
}
