use crate::models::{Content, Part};

pub struct Session {
    pub history: Vec<Content>,
    pub system_prompt: String,
}

impl Session {
    pub fn new(system_prompt: &str) -> Self {
        Self {
            history: vec![],
            system_prompt: system_prompt.to_string(),
        }
    }

    pub fn push_user(&mut self, text: &str) {
        self.history.push(Content {
            role: "user".to_string(),
            parts: vec![Part { text: text.to_string() }],
        });
    }

    pub fn push_model(&mut self, text: &str) {
        self.history.push(Content {
            role: "model".to_string(),
            parts: vec![Part { text: text.to_string() }],
        });
    }

    /// Keep last N turns to avoid exceeding context limits
    pub fn trim_to(&mut self, max_turns: usize) {
        let max_entries = max_turns * 2;
        if self.history.len() > max_entries {
            let drain_count = self.history.len() - max_entries;
            self.history.drain(0..drain_count);
        }
    }
}