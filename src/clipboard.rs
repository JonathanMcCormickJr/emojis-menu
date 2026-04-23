use std::time::{Duration, Instant};

use anyhow::Result;
use arboard::Clipboard;

const INACTIVITY_TIMEOUT: Duration = Duration::from_secs(30);

pub struct ClipboardBuffer {
    clipboard: Clipboard,
    buffer: String,
    last_pick: Option<Instant>,
}

impl ClipboardBuffer {
    pub fn new() -> Result<Self> {
        Ok(Self {
            clipboard: Clipboard::new()?,
            buffer: String::new(),
            last_pick: None,
        })
    }

    pub fn append(&mut self, emoji: &str) -> Result<()> {
        self.reset_if_stale();
        self.buffer.push_str(emoji);
        self.last_pick = Some(Instant::now());
        self.clipboard.set_text(self.buffer.clone())?;
        Ok(())
    }

    pub fn tick(&mut self) {
        self.reset_if_stale();
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    fn reset_if_stale(&mut self) {
        if let Some(last) = self.last_pick {
            if last.elapsed() >= INACTIVITY_TIMEOUT {
                self.buffer.clear();
                self.last_pick = None;
            }
        }
    }
}
