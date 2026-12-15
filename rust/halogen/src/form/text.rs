//! The text that a field shows around its input: its hint, its helper text and its slots, as a
//! label or as Markdown that the server renders and sanitizes.

use pulldown_cmark::{Options, Parser, html};

use super::fields::rich_editor::sanitize_html;
use crate::i18n::{Catalog, Label};
use crate::schema::{Color, FieldSlot, Icon};

/// Text that a field shows beside its label or under its input: a label, words or a catalog's key
/// as in `hint("Optional")` or `hint(Forge::Optional)`, or Markdown, as in
/// `helper_text(Text::markdown("Use **https**."))`. A label resolves in the request's locale. The
/// server renders the Markdown and sanitizes the HTML with the rich editor's allow-list before any
/// page receives it.
#[derive(Debug, Clone)]
pub struct Text(Content);

#[derive(Debug, Clone)]
enum Content {
    Words(Label),
    Html(String),
}

impl Text {
    /// A label, shown as it resolves.
    pub fn plain(text: impl Into<Label>) -> Self {
        Self(Content::Words(text.into()))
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

    /// The words in the request's locale, when the text is a label.
    pub(crate) fn plain_text(&self) -> Option<String> {
        match &self.0 {
            Content::Words(label) => Some(label.text()),
            Content::Html(_) => None,
        }
    }

    /// The sanitized HTML, when the text is Markdown.
    pub(crate) fn html(&self) -> Option<String> {
        match &self.0 {
            Content::Words(_) => None,
            Content::Html(html) => Some(html.clone()),
        }
    }
}

impl From<Label> for Text {
    fn from(label: Label) -> Self {
        Self::plain(label)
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

impl From<&String> for Text {
    fn from(text: &String) -> Self {
        Self::plain(text)
    }
}

impl<C: Catalog> From<C> for Text {
    fn from(key: C) -> Self {
        Self::plain(key)
    }
}

/// What a field shows after its label, with [`after_label`](crate::form::TextInput::after_label),
/// or under its input, with [`below_content`](crate::form::TextInput::below_content), as in
/// `below_content(Slot::character_count())`.
#[derive(Debug, Clone)]
pub struct Slot(Part);

#[derive(Debug, Clone)]
enum Part {
    Text {
        text: Option<Text>,
        icon: Option<Icon>,
        color: Option<Color>,
    },
    CharacterCount,
}

impl Slot {
    /// A text, which [`icon`](Self::icon) and [`color`](Self::color) can mark.
    pub fn text(text: impl Into<Text>) -> Self {
        Self(Part::Text {
            text: Some(text.into()),
            icon: None,
            color: None,
        })
    }

    /// An icon alone, which [`color`](Self::color) can color.
    pub fn icon(icon: Icon) -> Self {
        Self(Part::Text {
            text: None,
            icon: Some(icon),
            color: None,
        })
    }

    /// How many characters the field's value holds as the user types, out of its `max_length` when
    /// it has one, as in "42 / 160".
    pub fn character_count() -> Self {
        Self(Part::CharacterCount)
    }

    /// Shows `icon` before the text.
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        if let Part::Text { icon: slot, .. } = &mut self.0 {
            *slot = Some(icon);
        }
        self
    }

    /// Colors the text and its icon.
    pub fn color(mut self, color: Color) -> Self {
        if let Part::Text { color: slot, .. } = &mut self.0 {
            *slot = Some(color);
        }
        self
    }

    pub(crate) fn is_character_count(&self) -> bool {
        matches!(self.0, Part::CharacterCount)
    }

    /// The slot as the request's page shows it, its text in the request's locale.
    pub(crate) fn to_schema(&self) -> FieldSlot {
        match &self.0 {
            Part::Text { text, icon, color } => FieldSlot::Text {
                text: text.as_ref().and_then(Text::plain_text),
                html: text.as_ref().and_then(Text::html),
                icon: *icon,
                color: *color,
            },
            Part::CharacterCount => FieldSlot::CharacterCount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::TestCatalog;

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

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn a_catalogs_text_resolves_in_the_requests_locale(_app: laravel::Application) {
        let text = Text::from(TestCatalog::Calendar);
        let slot = Slot::text(TestCatalog::Calendar);
        assert_eq!(text.plain_text().as_deref(), Some("Calendar"));
        crate::i18n::set_locale("vi");
        assert_eq!(text.plain_text().as_deref(), Some("Lịch"));
        assert!(
            matches!(slot.to_schema(), FieldSlot::Text { text: Some(text), .. } if text == "Lịch"),
            "a slot words its text as the page renders"
        );
    }
}
