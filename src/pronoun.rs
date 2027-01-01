use crate::settings::Settings;

/// Pronoun forms: subject ("they"), object ("them"), possessive ("their").
#[derive(Debug, Clone, Default)]
pub struct PronounForms {
    pub subject: String,
    pub object: String,
    pub possessive: String,
}

impl PronounForms {
    pub fn from_settings(settings: &Settings) -> Self {
        let raw = settings.get_str("pronoun");
        let value = raw.trim().to_lowercase();
        if value.is_empty() || value == "they" {
            return Self {
                subject: "they".to_string(),
                object: "them".to_string(),
                possessive: "their".to_string(),
            };
        }
        let parts: Vec<&str> = value
            .split(|c: char| c == '/' || c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .collect();
        let subject = parts.first().copied().unwrap_or("they").to_string();
        let object = parts.get(1).copied().unwrap_or(&subject).to_string();
        let possessive = if let Some(p) = parts.get(2) {
            p.to_string()
        } else if subject == "she" {
            "her".to_string()
        } else if subject == "he" {
            "his".to_string()
        } else {
            format!("{}s", subject)
        };
        Self {
            subject,
            object,
            possessive,
        }
    }

    /// Replace explicit placeholders {they}, {them}, {their}, {theirs}.
    /// Words where "them" refers to objects (barriers, gloves, keys) are left
    /// alone because they don't use braces.
    pub fn apply(&self, text: &str) -> String {
        let mut out = text.to_string();
        out = out.replace("{theirs}", &self.possessive);
        out = out.replace("{their}", &self.possessive);
        out = out.replace("{them}", &self.object);
        out = out.replace("{they}", &self.subject);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_pronouns() {
        let s = Settings::default();
        let p = PronounForms::from_settings(&s);
        assert_eq!(p.subject, "they");
        assert_eq!(p.object, "them");
        assert_eq!(p.possessive, "their");
    }

    #[test]
    fn test_apply() {
        let forms = PronounForms {
            subject: "she".to_string(),
            object: "her".to_string(),
            possessive: "her".to_string(),
        };
        assert_eq!(forms.apply("{they} is here"), "she is here");
        assert_eq!(forms.apply("Tell {them}"), "Tell her");
        assert_eq!(forms.apply("{their} car"), "her car");
        assert_eq!(forms.apply("{theirs}"), "her");
    }
}
