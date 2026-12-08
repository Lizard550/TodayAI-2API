use super::init::emit;

pub const G: &str = "\x1b[1;32m";
pub const Y: &str = "\x1b[1;33m";
pub const R: &str = "\x1b[1;31m";

pub fn lg(msg: &str) {
    emit(G, msg);
}

pub fn ly(msg: &str) {
    emit(Y, msg);
}

pub fn lr(msg: &str) {
    emit(R, msg);
}

pub fn clean_text(value: &str, fallback: &str) -> String {
    let mut text = String::with_capacity(value.len());
    for ch in value.chars() {
        if "[]|#!@$%^&*()-".contains(ch) {
            text.push(' ');
        } else {
            text.push(ch);
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        fallback.to_string()
    } else {
        text
    }
}

pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 18 {
        return String::from("**");
    }
    let head: String = chars[..8].iter().collect();
    let tail: String = chars[chars.len() - 6..].iter().collect();
    format!("{}**{}", head, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_keeps_the_head_and_the_tail() {
        let masked = mask_secret("sk-today-abcdefghijklmnopqrstuvwxyz");
        assert!(masked.starts_with("sk-today"));
        assert!(masked.contains("**"));
        assert!(masked.ends_with("uvwxyz"));
    }

    #[test]
    fn a_short_secret_is_hidden_completely() {
        assert_eq!(mask_secret("sk-short"), "**");
    }

    #[test]
    fn clean_text_removes_the_banned_symbols() {
        assert_eq!(
            clean_text("quota (denied) [429]", "unknown"),
            "quota denied 429"
        );
    }

    #[test]
    fn clean_text_falls_back_on_empty_input() {
        assert_eq!(clean_text("   ", "unknown"), "unknown");
    }
}
