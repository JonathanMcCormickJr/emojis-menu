use std::collections::HashSet;

use anyhow::Result;
use emojis::{Emoji, Group};
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

use crate::clipboard::ClipboardBuffer;
use crate::history::History;

pub enum Row {
    Header(Group),
    RecentHeader,
    Emoji(&'static Emoji),
    Variant(&'static Emoji),
}

pub struct App {
    pub query: String,
    pub rows: Vec<Row>,
    pub cursor: usize,
    pub clipboard: ClipboardBuffer,
    pub history: History,
    pub should_quit: bool,
    expanded: HashSet<&'static str>,
}

impl App {
    pub fn new() -> Result<Self> {
        let history = History::load()?;
        let clipboard = ClipboardBuffer::new()?;
        let mut app = Self {
            query: String::new(),
            rows: Vec::new(),
            cursor: 0,
            clipboard,
            history,
            should_quit: false,
            expanded: HashSet::new(),
        };
        app.rebuild_rows();
        app.snap_cursor_to_emoji();
        Ok(app)
    }

    pub fn tick(&mut self) {
        self.clipboard.tick();
    }

    pub fn move_up(&mut self) {
        let mut idx = self.cursor;
        while idx > 0 {
            idx -= 1;
            if self.is_selectable(idx) {
                self.cursor = idx;
                return;
            }
        }
    }

    pub fn move_down(&mut self) {
        let mut idx = self.cursor;
        while idx + 1 < self.rows.len() {
            idx += 1;
            if self.is_selectable(idx) {
                self.cursor = idx;
                return;
            }
        }
    }

    fn is_selectable(&self, idx: usize) -> bool {
        matches!(
            self.rows.get(idx),
            Some(Row::Emoji(_)) | Some(Row::Variant(_))
        )
    }

    pub fn page_up(&mut self) {
        let current_group = self.group_at(self.cursor);
        let mut idx = self.cursor;
        while idx > 0 {
            idx -= 1;
            if self.group_at(idx) != current_group {
                self.cursor = idx;
                self.snap_cursor_to_emoji();
                return;
            }
        }
        self.cursor = 0;
        self.snap_cursor_to_emoji();
    }

    pub fn page_down(&mut self) {
        let current_group = self.group_at(self.cursor);
        let mut idx = self.cursor;
        while idx + 1 < self.rows.len() {
            idx += 1;
            if self.group_at(idx) != current_group {
                self.cursor = idx;
                self.snap_cursor_to_emoji();
                return;
            }
        }
    }

    pub fn select(&mut self) -> Result<()> {
        let emoji = match self.rows.get(self.cursor) {
            Some(Row::Emoji(e)) | Some(Row::Variant(e)) => *e,
            _ => return Ok(()),
        };
        let s = emoji.as_str();
        self.clipboard.append(s)?;
        self.history.record(s);
        self.history.save()?;
        Ok(())
    }

    pub fn toggle_variants(&mut self) {
        let emoji = match self.rows.get(self.cursor) {
            Some(Row::Emoji(e)) => *e,
            _ => return,
        };
        if emoji.skin_tones().is_none() {
            return;
        }
        let key = emoji.as_str();
        if self.expanded.contains(key) {
            self.expanded.remove(key);
        } else {
            self.expanded.insert(key);
        }
        self.rebuild_rows();
        self.focus_emoji(key);
    }

    fn focus_emoji(&mut self, s: &str) {
        for (i, row) in self.rows.iter().enumerate() {
            if let Row::Emoji(e) = row {
                if e.as_str() == s {
                    self.cursor = i;
                    return;
                }
            }
        }
        self.snap_cursor_to_emoji();
    }

    pub fn type_char(&mut self, c: char) {
        self.query.push(c);
        self.rebuild_rows();
        self.snap_cursor_to_emoji();
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.rebuild_rows();
        self.snap_cursor_to_emoji();
    }

    fn group_at(&self, idx: usize) -> Option<GroupKey> {
        let mut last = None;
        for (i, row) in self.rows.iter().enumerate() {
            match row {
                Row::Header(g) => last = Some(GroupKey::Group(*g)),
                Row::RecentHeader => last = Some(GroupKey::Recent),
                Row::Emoji(_) | Row::Variant(_) => {}
            }
            if i == idx {
                return last;
            }
        }
        last
    }

    fn rebuild_rows(&mut self) {
        self.rows.clear();

        if self.query.is_empty() {
            if !self.history.recent.is_empty() {
                self.rows.push(Row::RecentHeader);
                let recent: Vec<&'static Emoji> = self
                    .history
                    .recent
                    .iter()
                    .filter_map(|s| emojis::get(s))
                    .collect();
                for e in recent {
                    self.push_emoji_with_variants(e);
                }
            }

            let mut current_group: Option<Group> = None;
            for e in emojis::iter() {
                let g = e.group();
                if current_group != Some(g) {
                    self.rows.push(Row::Header(g));
                    current_group = Some(g);
                }
                self.push_emoji_with_variants(e);
            }
        } else {
            let matcher = SkimMatcherV2::default();
            let mut scored: Vec<(i64, &'static Emoji)> = emojis::iter()
                .filter_map(|e| {
                    let name_score = matcher.fuzzy_match(e.name(), &self.query);
                    let code_score = e
                        .shortcode()
                        .and_then(|s| matcher.fuzzy_match(s, &self.query));
                    let best = [name_score, code_score]
                        .into_iter()
                        .flatten()
                        .max();
                    best.map(|s| (s, e))
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, e) in scored {
                self.push_emoji_with_variants(e);
            }
        }
    }

    fn push_emoji_with_variants(&mut self, e: &'static Emoji) {
        self.rows.push(Row::Emoji(e));
        if !self.expanded.contains(e.as_str()) {
            return;
        }
        let Some(variants) = e.skin_tones() else {
            return;
        };
        for v in variants {
            if v.as_str() != e.as_str() {
                self.rows.push(Row::Variant(v));
            }
        }
    }

    fn snap_cursor_to_emoji(&mut self) {
        if self.rows.is_empty() {
            self.cursor = 0;
            return;
        }
        if self.cursor >= self.rows.len() {
            self.cursor = self.rows.len() - 1;
        }
        if self.is_selectable(self.cursor) {
            return;
        }
        let mut forward = self.cursor;
        while forward < self.rows.len() {
            if self.is_selectable(forward) {
                self.cursor = forward;
                return;
            }
            forward += 1;
        }
        let mut backward = self.cursor;
        while backward > 0 {
            backward -= 1;
            if self.is_selectable(backward) {
                self.cursor = backward;
                return;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupKey {
    Recent,
    Group(Group),
}
