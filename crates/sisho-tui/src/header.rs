//! Top header bar widget with application name, optional context, and tab strip.

use std::borrow::Cow;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::theme::Theme;

/// A single selectable view tab rendered inside [`HeaderBar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem<'a> {
    /// Shortcut key shown in brackets before the label.
    pub key: &'a str,
    /// Human-readable tab label.
    pub label: Cow<'a, str>,
    /// Whether this tab is currently active.
    pub active: bool,
    /// Optional numeric count displayed as `(N)` after the label.
    pub badge: Option<usize>,
}

impl<'a> TabItem<'a> {
    /// Creates a tab item without a badge count.
    pub fn new(key: &'a str, label: impl Into<Cow<'a, str>>, active: bool) -> Self {
        Self {
            key,
            label: label.into(),
            active,
            badge: None,
        }
    }

    /// Attaches a numeric badge count rendered as `(count)` after the tab label.
    pub fn badge(mut self, count: usize) -> Self {
        self.badge = Some(count);
        self
    }
}

/// Top chrome bar displaying the application title, optional context, and view tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderBar<'a> {
    app_name: &'a str,
    context: Option<Cow<'a, str>>,
    tabs: Vec<TabItem<'a>>,
}

impl<'a> HeaderBar<'a> {
    /// Creates a header bar for `app_name` with no context and no tabs.
    pub fn new(app_name: &'a str) -> Self {
        Self {
            app_name,
            context: None,
            tabs: Vec::new(),
        }
    }

    /// Sets an optional context string rendered as `· <context>` beside the app name.
    pub fn context(mut self, context: impl Into<Cow<'a, str>>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Populates the tab strip rendered after the header title and context.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabItem<'a>>) -> Self {
        self.tabs = tabs.into_iter().collect();
        self
    }

    /// Renders the header bar into `area` using `theme`.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme.unfocused_border_style());
        let inner_width = block.inner(area).width as usize;

        let title_span = Span::styled(
            format!(" {} ", self.app_name),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        );
        let context_span = self.context.as_ref().map(|context| {
            let suffix = if self.tabs.is_empty() { "" } else { "   " };
            Span::styled(
                format!("· {context}{suffix}"),
                Style::default().fg(theme.muted),
            )
        });

        let rendered_tabs: Vec<(String, usize, Style)> = self
            .tabs
            .iter()
            .map(|tab| {
                let text = match tab.badge {
                    Some(count) => format!(" [{}] {} ({count}) ", tab.key, tab.label),
                    None => format!(" [{}] {} ", tab.key, tab.label),
                };
                let width = Span::raw(&text).width();
                let style = if tab.active {
                    theme.active_tab_style()
                } else {
                    theme.inactive_tab_style()
                };
                (text, width, style)
            })
            .collect();

        let total_tabs_width: usize = rendered_tabs.iter().map(|(_, w, _)| *w).sum::<usize>()
            + rendered_tabs.len().saturating_sub(1);

        let title_width = title_span.width();
        let context_width = context_span.as_ref().map_or(0, Span::width);
        let show_context = match context_span {
            Some(_) if self.tabs.is_empty() => true,
            Some(_) => title_width + context_width + total_tabs_width <= inner_width,
            None => false,
        };

        let mut spans = Vec::with_capacity(4 + rendered_tabs.len() * 2);
        spans.push(title_span);
        if show_context && let Some(ctx) = context_span {
            spans.push(ctx);
        }

        if !rendered_tabs.is_empty() {
            let prefix_width = if show_context {
                title_width + context_width
            } else {
                title_width
            };
            let available_width = inner_width.saturating_sub(prefix_width);
            let active_idx = self.tabs.iter().position(|t| t.active).unwrap_or(0);
            let (start, end) = visible_tab_window(&rendered_tabs, active_idx, available_width);

            if start > 0 {
                spans.push(Span::styled("◀ ", Style::default().fg(theme.muted)));
            }
            for (offset, (text, _, style)) in rendered_tabs[start..end].iter().enumerate() {
                if offset > 0 {
                    spans.push(Span::raw(" "));
                }
                spans.push(Span::styled(text.clone(), *style));
            }
            if end < rendered_tabs.len() {
                spans.push(Span::styled(" ▶", Style::default().fg(theme.muted)));
            }
        }

        let paragraph = Paragraph::new(Line::from(spans)).block(block);
        frame.render_widget(paragraph, area);
    }
}

fn visible_tab_window<T>(
    tabs: &[(String, usize, T)],
    active_idx: usize,
    available_width: usize,
) -> (usize, usize) {
    let n = tabs.len();
    if n == 0 {
        return (0, 0);
    }

    let total_width: usize =
        tabs.iter().map(|(_, w, _)| *w).sum::<usize>() + n.saturating_sub(1);
    if total_width <= available_width {
        return (0, n);
    }

    let mut start = active_idx.min(n - 1);
    let mut end = start + 1;

    let fits = |s: usize, e: usize| -> bool {
        let left_ind = if s > 0 { 2 } else { 0 };
        let right_ind = if e < n { 2 } else { 0 };
        let tabs_w: usize = tabs[s..e].iter().map(|(_, w, _)| *w).sum::<usize>()
            + (e - s).saturating_sub(1);
        left_ind + tabs_w + right_ind <= available_width
    };

    loop {
        let mut expanded = false;
        if end < n && fits(start, end + 1) {
            end += 1;
            expanded = true;
        }
        if start > 0 && fits(start - 1, end) {
            start -= 1;
            expanded = true;
        }
        if !expanded {
            break;
        }
    }

    (start, end)
}
