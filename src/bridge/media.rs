use base64::Engine;
use serde_json::Value;

pub const MAX_UPLOAD: usize = 20 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Media {
    pub name: String,
    pub mime: String,
    pub data: Option<Vec<u8>>,
    pub url: Option<String>,
}

pub fn name_for(mime: &str) -> String {
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        "text/markdown" => "md",
        _ => "bin",
    };
    format!("upload.{}", ext)
}

pub fn from_data(mime: &str, payload: &str) -> Option<Media> {
    let cleaned = payload.trim();
    let (head, body) = cleaned.split_once(',').unwrap_or(("", cleaned));
    let detected = head
        .trim()
        .trim_start_matches("data:")
        .split(';')
        .next()
        .unwrap_or("")
        .to_string();
    let mime = if mime.is_empty() {
        detected
    } else {
        mime.to_string()
    };
    if mime.is_empty() {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body.trim())
        .ok()?;
    if bytes.is_empty() || bytes.len() > MAX_UPLOAD {
        return None;
    }
    Some(Media {
        name: name_for(&mime),
        mime,
        data: Some(bytes),
        url: None,
    })
}

fn from_url(url: &str) -> Option<Media> {
    let url = url.trim();
    if url.starts_with("data:") {
        return from_data("", url);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return None;
    }
    Some(Media {
        name: String::from("upload.bin"),
        mime: String::new(),
        data: None,
        url: Some(url.to_string()),
    })
}

fn block_media(block: &Value) -> Option<Media> {
    let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "image_url" | "input_image" => {
            let holder = block.get("image_url").unwrap_or(block);
            if let Some(text) = holder.as_str() {
                return from_url(text);
            }
            let url = holder.get("url").and_then(Value::as_str).unwrap_or("");
            from_url(url)
        }
        "image" | "document" | "file" => {
            let source = block
                .get("source")
                .or_else(|| block.get("file"))
                .unwrap_or(block);
            let mime = source
                .get("media_type")
                .and_then(Value::as_str)
                .unwrap_or("");
            let kind = source.get("type").and_then(Value::as_str).unwrap_or("");
            if kind == "url" || kind == "image" {
                if let Some(url) = source.get("url").and_then(Value::as_str) {
                    let found = from_url(url);
                    if found.is_some() {
                        return found;
                    }
                }
            }
            let payload = source
                .get("data")
                .or_else(|| source.get("file_data"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if payload.is_empty() {
                let url = source.get("url").and_then(Value::as_str).unwrap_or("");
                return from_url(url);
            }
            let mut found = from_data(mime, payload)?;
            if let Some(name) = source.get("filename").and_then(Value::as_str) {
                if !name.is_empty() {
                    found.name = name.to_string();
                }
            }
            if let Some(name) = block.get("filename").and_then(Value::as_str) {
                if !name.is_empty() {
                    found.name = name.to_string();
                }
            }
            Some(found)
        }
        _ => None,
    }
}

pub fn collect(content: &Value) -> Vec<Media> {
    let Some(blocks) = content.as_array() else {
        return Vec::new();
    };
    let mut out: Vec<Media> = Vec::new();
    for block in blocks {
        if let Some(item) = block_media(block) {
            let duplicate = out.iter().any(|known| {
                known.name == item.name
                    && known.mime == item.mime
                    && known.url == item.url
                    && known.data.as_ref().map(|bytes| bytes.len())
                        == item.data.as_ref().map(|bytes| bytes.len())
            });
            if !duplicate {
                out.push(item);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_data_url_image_is_decoded() {
        let content = json!([{ "type": "image_url", "image_url": { "url": "data:image/png;base64,aGVsbG8=" } }]);
        let found = collect(&content);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].mime, "image/png");
        assert_eq!(found[0].data.as_ref().map(|bytes| bytes.len()), Some(5));
    }

    #[test]
    fn an_anthropic_base64_block_is_decoded() {
        let content = json!([{ "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": "aGVsbG8=" } }]);
        let found = collect(&content);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].mime, "image/jpeg");
    }

    #[test]
    fn a_remote_url_is_kept_for_later() {
        let content = json!([{ "type": "image_url", "image_url": "https://x.test/a.png" }]);
        let found = collect(&content);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url.as_deref(), Some("https://x.test/a.png"));
    }

    #[test]
    fn plain_text_carries_no_media() {
        let content = json!([{ "type": "text", "text": "hi" }]);
        assert!(collect(&content).is_empty());
    }
}
