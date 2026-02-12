use serde::{Deserialize, Serialize};

fn parse_suggestions(raw: &str, n: u8) -> Vec<String> {
    if n == 1 {
        return vec![raw.trim().to_string()];
    }

    raw.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            // Match lines starting with "1.", "2.", etc.
            let rest = trimmed.strip_prefix(|c: char| c.is_ascii_digit())?;
            let rest = rest.strip_prefix('.')?;
            Some(rest.trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub mod openai {
    use super::*;

    #[derive(Serialize)]
    struct Request {
        model: String,
        messages: Vec<Message>,
        temperature: f32,
    }

    #[derive(Serialize)]
    struct Message {
        role: String,
        content: String,
    }

    #[derive(Deserialize)]
    struct Response {
        choices: Vec<Choice>,
    }

    #[derive(Deserialize)]
    struct Choice {
        message: ChoiceMessage,
    }

    #[derive(Deserialize)]
    struct ChoiceMessage {
        content: String,
    }

    pub fn complete(
        key: &str,
        model: &str,
        system: &str,
        user: &str,
        n: u8,
    ) -> Result<Vec<String>, String> {
        let body = Request {
            model: model.to_string(),
            messages: vec![
                Message {
                    role: "system".to_string(),
                    content: system.to_string(),
                },
                Message {
                    role: "user".to_string(),
                    content: user.to_string(),
                },
            ],
            temperature: 0.7,
        };

        let resp: Response = ureq::post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", &format!("Bearer {key}"))
            .send_json(&body)
            .map_err(|e| format!("OpenAI request failed: {e}"))?
            .body_mut()
            .read_json()
            .map_err(|e| format!("failed to parse OpenAI response: {e}"))?;

        let content = resp
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| "OpenAI returned no choices".to_string())?;

        Ok(parse_suggestions(&content, n))
    }
}

pub mod anthropic {
    use super::*;

    #[derive(Serialize)]
    struct Request {
        model: String,
        max_tokens: u32,
        system: String,
        messages: Vec<Message>,
        temperature: f32,
    }

    #[derive(Serialize)]
    struct Message {
        role: String,
        content: String,
    }

    #[derive(Deserialize)]
    struct Response {
        content: Vec<ContentBlock>,
    }

    #[derive(Deserialize)]
    struct ContentBlock {
        text: String,
    }

    pub fn complete(
        key: &str,
        model: &str,
        system: &str,
        user: &str,
        n: u8,
    ) -> Result<Vec<String>, String> {
        let body = Request {
            model: model.to_string(),
            max_tokens: 1024,
            system: system.to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: user.to_string(),
            }],
            temperature: 0.7,
        };

        let resp: Response = ureq::post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01")
            .send_json(&body)
            .map_err(|e| format!("Anthropic request failed: {e}"))?
            .body_mut()
            .read_json()
            .map_err(|e| format!("failed to parse Anthropic response: {e}"))?;

        let text = resp
            .content
            .first()
            .map(|b| b.text.clone())
            .ok_or_else(|| "Anthropic returned no content".to_string())?;

        Ok(parse_suggestions(&text, n))
    }
}
