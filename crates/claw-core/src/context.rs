use anyhow::Result;

pub struct ContextManager {
    max_tokens: usize,
    current_tokens: usize,
}

impl ContextManager {
    pub fn new(max_tokens: usize) -> Self {
        Self {
            max_tokens,
            current_tokens: 0,
        }
    }

    pub fn can_add(&self, tokens: usize) -> bool {
        self.current_tokens + tokens <= self.max_tokens
    }

    pub fn add_tokens(&mut self, tokens: usize) {
        self.current_tokens += tokens;
    }

    pub fn reset(&mut self) {
        self.current_tokens = 0;
    }

    pub fn get_usage(&self) -> (usize, usize) {
        (self.current_tokens, self.max_tokens)
    }
}
