//! Tool-switcher modal state and rendering primitives.

use std::borrow::Cow;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{modal::ModalFrame, theme::Theme};

/// A single tool entry displayed in [`draw_switcher_modal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitcherItem<'a> {
    /// Subcommand word (e.g. `"board"`, `"desk"`, `"history"`).
    pub word: Cow<'a, str>,
    /// Optional version string.
    pub version: Option<Cow<'a, str>>,
    /// Optional one-line description rendered beneath the tool name.
    pub about: Option<Cow<'a, str>>,
    /// Whether this item represents the currently running tool.
    pub is_current: bool,
}

impl<'a> SwitcherItem<'a> {
    /// Creates a switcher item for `word`.
    pub fn new(word: impl Into<Cow<'a, str>>) -> Self {
        Self {
            word: word.into(),
            version: None,
            about: None,
            is_current: false,
        }
    }

    /// Sets the optional version string.
    pub fn version(mut self, version: impl Into<Cow<'a, str>>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// Sets the optional one-line description.
    pub fn about(mut self, about: impl Into<Cow<'a, str>>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// Marks whether this item is the currently running tool.
    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }
}

/// Interactive selection state for [`draw_switcher_modal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwitcherState {
    /// Whether the switcher modal is currently open.
    pub is_open: bool,
    /// Index of the currently highlighted item.
    pub selected: usize,
}

impl SwitcherState {
    /// Opens the switcher modal and places the cursor on the first non-current item if possible.
    pub fn open(&mut self, items: &[SwitcherItem<'_>]) {
        self.is_open = true;
        self.selected = items.iter().position(|item| !item.is_current).unwrap_or(0);
    }

    /// Closes the switcher modal.
    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Moves the selection cursor up by one item, clamped to `[0, len)`.
    pub fn move_up(&mut self, len: usize) {
        if len == 0 {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(len - 1).saturating_sub(1);
        }
    }

    /// Moves the selection cursor down by one item, clamped to `[0, len)`.
    pub fn move_down(&mut self, len: usize) {
        if len == 0 {
            self.selected = 0;
        } else {
            self.selected = (self.selected + 1).min(len - 1);
        }
    }

    /// Clamps the selection index to `[0, len)`.
    pub fn clamp(&mut self, len: usize) {
        if len == 0 {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(len - 1);
        }
    }

    /// Returns the selected target word, or `None` if out of bounds or `is_current`.
    pub fn selected_target<'a>(&self, items: &'a [SwitcherItem<'a>]) -> Option<&'a str> {
        items
            .get(self.selected)
            .filter(|item| !item.is_current)
            .map(|item| item.word.as_ref())
    }
}

/// Renders a centered tool-switcher modal inside [`ModalFrame::new(" Switch Tool ", 70, 68)`].
pub fn draw_switcher_modal(
    frame: &mut Frame,
    area: Rect,
    items: &[SwitcherItem<'_>],
    state: &SwitcherState,
    theme: &Theme,
) {
    let inner = ModalFrame::new(" Switch Tool ", 70, 68).render(frame, area, theme);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    if items.is_empty() {
        let empty = Paragraph::new(Line::from(Span::styled(
            "No switchable tools available.",
            Style::default().fg(theme.muted),
        )));
        frame.render_widget(empty, inner);
        return;
    }

    let selected = state.selected.min(items.len() - 1);
    let mut lines = Vec::new();
    let mut sel_start = 0usize;
    let mut sel_end = 0usize;

    for (idx, item) in items.iter().enumerate() {
        let item_start = lines.len();
        let is_selected = idx == selected;

        let cursor = if is_selected { "> " } else { "  " };
        let cursor_style = if is_selected {
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        let word_style = if item.is_current {
            Style::default().fg(theme.muted)
        } else if is_selected {
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let mut spans = vec![
            Span::styled(cursor, cursor_style),
            Span::styled(item.word.as_ref(), word_style),
        ];
        if let Some(version) = &item.version {
            spans.push(Span::styled(
                format!(" v{version}"),
                Style::default().fg(theme.muted),
            ));
        }
        if item.is_current {
            spans.push(Span::styled(" [current]", Style::default().fg(theme.muted)));
        }
        lines.push(Line::from(spans));

        if let Some(about) = &item.about {
            lines.push(Line::from(Span::styled(
                format!("  {about}"),
                Style::default().fg(theme.muted),
            )));
        }

        if is_selected {
            sel_start = item_start;
            sel_end = lines.len();
        }
    }

    let viewport_height = inner.height as usize;
    let scroll_offset = if sel_end <= viewport_height {
        0
    } else {
        (sel_end - viewport_height).min(sel_start)
    };

    frame.render_widget(
        Paragraph::new(lines).scroll((scroll_offset as u16, 0)),
        inner,
    );
}
