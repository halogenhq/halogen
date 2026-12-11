//! The text that a field shows around its input: its hint, its helper text and its slots, as words
//! or as Markdown that the server renders and sanitizes.

use pulldown_cmark::{Options, Parser, html};

use super::fields::rich_editor::sanitize_html;
use crate::schema::{Color, FieldSlot, Icon};

/// Text that a field shows beside its label or under its input: words, as in `hint("Optional")`,
/// or Markdown, as in `helper_text(Text::markdown("Use **https**."))`. The server renders the
/// Markdown and sanitizes the HTML with the rich editor's allow-list before any page receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text(Content);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Content {
    Plain(String),
    Html(String),
}

impl Text {
    /// Words shown as they are.
    pub fn plain(text: impl Into<String>) -> Self {
        Self(Content::Plain(text.into()))
    }

    /// Markdown, with links, emphasis, code and lists, rendered to HTML on the server and sanitized.
    pub fn markdown(markdown: impl AsRef<str>) -> Self {
        let mut rendered = String::new();
        html::push_html(
            &mut rendered,
            Parser::new_ext(markdown.as_ref(), Options::ENABLE_STRIKETHROUGH),
        );
        let rendered = rendered.trim();
        // A single paragraph reads as a line of text beside a label or under an input.
        let rendered = match rendered
            .strip_prefix("<p>")
            .and_then(|inner| inner.strip_suffix("</p>"))
        {
            Some(inner) if !inner.contains("<p>") => inner,
            _ => rendered,
        };
        Self(Content::Html(sanitize_html(rendered)))
    }

    /// The words, when the text is plain.
    pub(crate) fn plain_text(&self) -> Option<String> {
        match &self.0 {
            Content::Plain(text) => Some(text.clone()),
            Content::Html(_) => None,
        }
    }

    /// The sanitized HTML, when the text is Markdown.
    pub(crate) fn html(&self) -> Option<String> {
        match &self.0 {
            Content::Plain(_) => None,
            Content::Html(html) => Some(html.clone()),
        }
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

/// What a field shows after its label, with [`after_label`](crate::form::TextInput::after_label),
/// or under its input, with [`below_content`](crate::form::TextInput::below_content), as in
/// `below_content(Slot::character_count())`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot(FieldSlot);

impl Slot {
    /// A text, which [`icon`](Self::icon) and [`color`](Self::color) can mark.
    pub fn text(text: impl Into<Text>) -> Self {
        let text = text.into();
        Self(FieldSlot::Text {
            text: text.plain_text(),
            html: text.html(),
            icon: None,
            color: None,
        })
    }

    /// An icon alone, which [`color`](Self::color) can color.
    pub fn icon(icon: Icon) -> Self {
        Self(FieldSlot::Text {
            text: None,
            html: None,
            icon: Some(icon),
            color: None,
        })
    }

    /// How many characters the field's value holds as the user types, out of its `max_length` when
    /// it has one, as in "42 / 160".
    pub fn character_count() -> Self {
        Self(FieldSlot::CharacterCount)
    }

    /// Shows `icon` before the text.
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        if let FieldSlot::Text { icon: slot, .. } = &mut self.0 {
            *slot = Some(icon);
        }
        self
    }

    /// Colors the text and its icon.
    pub fn color(mut self, color: Color) -> Self {
        if let FieldSlot::Text { color: slot, .. } = &mut self.0 {
            *slot = Some(color);
        }
        self
    }

    pub(crate) fn is_character_count(&self) -> bool {
        matches!(self.0, FieldSlot::CharacterCount)
    }

    pub(crate) fn to_schema(&self) -> FieldSlot {
        self.0.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_renders_on_the_server_and_loses_what_is_unsafe() {
        let text = Text::markdown("Use **https**, as in [the guide](https://example.com/guide).");
        assert_eq!(
            text.html().unwrap(),
            "Use <strong>https</strong>, as in <a href=\"https://example.com/guide\" rel=\"noopener noreferrer \
             nofollow\">the guide</a>."
        );
        assert_eq!(text.plain_text(), None);
        let hostile = Text::markdown("[x](javascript:alert(1)) <script>alert(1)</script><img src=x onerror=alert(1)>");
        let html = hostile.html().unwrap();
        assert!(
            !html.contains("javascript:") && !html.contains("<script") && !html.contains("onerror"),
            "{html}"
        );
        assert_eq!(
            Text::markdown("One.\n\nTwo.").html().unwrap(),
            "<p>One.</p>\n<p>Two.</p>"
        );
    }

    #[test]
    fn words_stay_as_they_are() {
        let text = Text::from("<b>Optional</b>");
        assert_eq!(text.plain_text().as_deref(), Some("<b>Optional</b>"));
        assert_eq!(text.html(), None);
    }

    #[test]
    fn a_slot_is_a_text_an_icon_or_a_count() {
        assert_eq!(
            Slot::text("Public")
                .prefix_icon(Icon::Globe)
                .color(Color::Success)
                .to_schema(),
            FieldSlot::Text {
                text: Some("Public".into()),
                html: None,
                icon: Some(Icon::Globe),
                color: Some(Color::Success),
            }
        );
        assert_eq!(
            Slot::character_count().color(Color::Danger).to_schema(),
            FieldSlot::CharacterCount
        );
    }
}
