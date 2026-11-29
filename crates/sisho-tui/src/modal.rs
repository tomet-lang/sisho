//! Centered modal dialog frame and structured keybinding help overlay.

use std::borrow::Cow;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::{footer::KeyHint, theme::Theme};

/// Computes a centered rectangle occupying `percent_x` by `percent_y` of `area`.
///
/// Percentages above `100` are clamped to `100`.
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let px = percent_x.min(100);
    let py = percent_y.min(100);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - py) / 2),
            Constraint::Percentage(py),
            Constraint::Percentage((100 - py) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - px) / 2),
            Constraint::Percentage(px),
            Constraint::Percentage((100 - px) / 2),
        ])
        .split(vertical[1])[1]
}

/// Computes a centered rectangle of exact `width` by `height` clamped to `area`.
pub fn centered_rect_exact(width: u16, height: u16, area: Rect) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w, h)
}

/// Centered, bordered modal container that clears its background and returns its inner area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModalFrame<'a> {
    title: Cow<'a, str>,
    percent_x: u16,
    percent_y: u16,
    border_color: Option<Color>,
}

impl<'a> ModalFrame<'a> {
    /// Creates a modal frame with `title` sized to `percent_x` by `percent_y` of the screen.
    pub fn new(title: impl Into<Cow<'a, str>>, percent_x: u16, percent_y: u16) -> Self {
        Self {
            title: title.into(),
            percent_x,
            percent_y,
            border_color: None,
        }
    }

    /// Overrides the modal border color (defaults to `theme.primary`).
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Clears the modal area, draws the outer bordered block, and returns its inner [`Rect`].
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) -> Rect {
        let modal = centered_rect(self.percent_x, self.percent_y, area);
        frame.render_widget(Clear, modal);

        let border_color = self.border_color.unwrap_or(theme.primary);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(self.title.as_ref().to_owned());
        let inner = block.inner(modal);
        frame.render_widget(block, modal);
        inner
    }
}

/// A single keybinding entry inside a [`HelpSection`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpRow<'a> {
    /// Key or shortcut chord displayed in the left column.
    pub keys: Cow<'a, str>,
    /// Description of the command or action displayed in the right column.
    pub description: Cow<'a, str>,
}

impl<'a> HelpRow<'a> {
    /// Creates a keybinding help row.
    pub fn new(keys: impl Into<Cow<'a, str>>, description: impl Into<Cow<'a, str>>) -> Self {
        Self {
            keys: keys.into(),
            description: description.into(),
        }
    }
}

/// A titled group of [`HelpRow`] items rendered inside [`draw_help_modal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpSection<'a> {
    /// Section heading text.
    pub title: Cow<'a, str>,
    /// Keybinding rows belonging to this section.
    pub rows: Vec<HelpRow<'a>>,
}

impl<'a> HelpSection<'a> {
    /// Creates a help section with `title` and `rows`.
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        rows: impl IntoIterator<Item = HelpRow<'a>>,
    ) -> Self {
        Self {
            title: title.into(),
            rows: rows.into_iter().collect(),
        }
    }
}

/// Renders a centered keybinding help overlay from `sections` and an optional `footer_hint`.
pub fn draw_help_modal<'a>(
    frame: &mut Frame,
    area: Rect,
    title: impl Into<Cow<'a, str>>,
    sections: &[HelpSection<'a>],
    footer_hint: Option<&str>,
    theme: &Theme,
) {
    let inner = ModalFrame::new(title, 76, 72).render(frame, area, theme);

    let mut lines = Vec::new();
    for (idx, section) in sections.iter().enumerate() {
        if idx > 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(
            section.title.as_ref(),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )));
        for row in &section.rows {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:<18}", row.keys),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(row.description.as_ref()),
            ]));
        }
    }

    if let Some(hint) = footer_hint {
        if !lines.is_empty() {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(
            hint,
            Style::default().fg(theme.muted),
        )));
    }

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

/// Formats `hints` horizontally as `[key] label` items, wrapping whole items to fit `max_width`.
pub fn wrap_key_hints<'a>(hints: &[KeyHint<'a>], max_width: u16, theme: &Theme) -> Vec<Line<'a>> {
    if hints.is_empty() {
        return Vec::new();
    }

    let limit = max_width as usize;
    let sep = " · ";
    let sep_width = Span::raw(sep).width();

    let mut lines: Vec<Line<'a>> = Vec::new();
    let mut current_spans: Vec<Span<'a>> = Vec::new();
    let mut current_width = 0usize;

    for hint in hints {
        let key_span = theme.key_span(format!("[{}]", hint.key));
        let label_span = Span::raw(format!(" {}", hint.label));
        let item_width = key_span.width() + label_span.width();

        if !current_spans.is_empty() && current_width + sep_width + item_width > limit {
            lines.push(Line::from(current_spans));
            current_spans = Vec::new();
            current_width = 0;
        }

        if !current_spans.is_empty() {
            current_spans.push(Span::styled(sep, Style::default().fg(theme.muted)));
            current_width += sep_width;
        }

        current_spans.push(key_span);
        current_spans.push(label_span);
        current_width += item_width;
    }

    if !current_spans.is_empty() {
        lines.push(Line::from(current_spans));
    }

    lines
}

/// Content-sized centered confirmation modal with wrapped body and horizontal wrapped actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmModal<'a> {
    title: Cow<'a, str>,
    body: Vec<Line<'a>>,
    actions: &'a [KeyHint<'a>],
    border_color: Option<Color>,
    percent_x: u16,
    min_width: u16,
    max_width: u16,
}

impl<'a> ConfirmModal<'a> {
    /// Creates a confirmation modal with `title`.
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            body: Vec::new(),
            actions: &[],
            border_color: None,
            percent_x: 66,
            min_width: 44,
            max_width: 72,
        }
    }

    /// Sets the body lines rendered above the action hints.
    pub fn body(mut self, body: impl Into<Vec<Line<'a>>>) -> Self {
        self.body = body.into();
        self
    }

    /// Sets the confirmation action hints rendered horizontally with item-level wrapping.
    pub fn actions(mut self, actions: &'a [KeyHint<'a>]) -> Self {
        self.actions = actions;
        self
    }

    /// Overrides the modal border color (defaults to `theme.primary`).
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Overrides the target width percentage and `[min_width, max_width]` bounds.
    pub fn width_range(mut self, percent_x: u16, min_width: u16, max_width: u16) -> Self {
        self.percent_x = percent_x;
        self.min_width = min_width;
        self.max_width = max_width.max(min_width);
        self
    }

    /// Renders the centered confirmation modal into `area` using `theme`.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        if area.width < 4 || area.height < 3 {
            return;
        }

        let pct_w = ((u32::from(area.width) * u32::from(self.percent_x.min(100))) / 100) as u16;
        let min_w = self.min_width.min(area.width);
        let max_w = self.max_width.min(area.width).max(min_w);
        let modal_w = pct_w.clamp(min_w, max_w);

        let pad_x: u16 = if modal_w >= 8 { 1 } else { 0 };
        let content_w = modal_w.saturating_sub(2 + pad_x * 2);

        let body_paragraph = Paragraph::new(self.body.clone()).wrap(Wrap { trim: false });
        let body_h = if self.body.is_empty() || content_w == 0 {
            0
        } else {
            wrapped_line_count(&self.body, content_w)
        };

        let action_lines = wrap_key_hints(self.actions, content_w, theme);
        let action_h = action_lines.len() as u16;
        let gap_h = u16::from(body_h > 0 && action_h > 0);
        let needed_content_h = body_h.saturating_add(gap_h).saturating_add(action_h);

        let pad_y: u16 = if area.height >= needed_content_h.saturating_add(4) {
            1
        } else {
            0
        };
        let modal_h = (2 + pad_y * 2 + needed_content_h).min(area.height);

        let modal = centered_rect_exact(modal_w, modal_h, area);
        frame.render_widget(Clear, modal);

        let border_color = self.border_color.unwrap_or(theme.primary);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(self.title.as_ref().to_owned());
        let inner = block.inner(modal);
        frame.render_widget(block, modal);

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let actual_pad_y = if inner.height >= needed_content_h.saturating_add(2) {
            1
        } else {
            0
        };
        let content = Rect {
            x: inner.x.saturating_add(pad_x),
            y: inner.y.saturating_add(actual_pad_y),
            width: inner.width.saturating_sub(pad_x * 2),
            height: inner.height.saturating_sub(actual_pad_y * 2),
        };
        if content.width == 0 || content.height == 0 {
            return;
        }

        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(body_h.min(content.height)),
                Constraint::Length(gap_h),
                Constraint::Min(0),
            ])
            .split(content);

        if body_h > 0 {
            frame.render_widget(body_paragraph, sections[0]);
        }
        if action_h > 0 && sections[2].height > 0 {
            frame.render_widget(Paragraph::new(action_lines), sections[2]);
        }
    }
}

fn wrapped_line_count(lines: &[Line<'_>], max_width: u16) -> u16 {
    let limit = max_width as usize;
    if limit == 0 {
        return 0;
    }

    let mut total = 0usize;
    for line in lines {
        let w = line.width();
        if w <= limit {
            total += 1;
            continue;
        }

        let text = line.to_string();
        let mut rows = 1usize;
        let mut cur = 0usize;
        for word in text.split(' ') {
            let word_w = Span::raw(word).width();
            if cur > 0 && cur + 1 + word_w <= limit {
                cur += 1 + word_w;
                continue;
            }
            if cur > 0 {
                rows += 1;
            }
            if word_w > limit {
                rows += (word_w - 1) / limit;
                cur = ((word_w - 1) % limit) + 1;
            } else {
                cur = word_w;
            }
        }
        total += rows;
    }

    total.min(u16::MAX as usize) as u16
}
