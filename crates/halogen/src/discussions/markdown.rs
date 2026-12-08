//! A message's Markdown as its readers see it.

use pulldown_cmark::{Event, Options, Parser, html};

use crate::form::fields::rich_editor::sanitize_html;

/// `markdown` rendered to HTML with GitHub's strikethrough, tables and task lists, where raw HTML
/// shows as the text it is, and then sanitized with the rich editor's allow-list, which drops a
/// link or an image whose URL has a scheme that the panel doesn't allow.
pub(crate) fn render(markdown: &str) -> String {
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        event => event,
    });
    let mut rendered = String::new();
    html::push_html(&mut rendered, events);
    sanitize_html(&rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_shows_as_text() {
        let rendered = render("<script>alert(1)</script>");
        assert!(!rendered.contains("<script"), "{rendered}");
        assert!(rendered.contains("&lt;script&gt;alert(1)&lt;/script&gt;"), "{rendered}");
    }

    #[test]
    fn inline_html_shows_as_text() {
        let rendered = render("Look <img src=x onerror=alert(1)> here");
        assert!(!rendered.contains("<img"), "{rendered}");
        assert!(rendered.contains("&lt;img"), "{rendered}");
    }

    #[test]
    fn a_javascript_link_is_dropped() {
        let rendered = render("[click](javascript:alert(1))");
        assert!(!rendered.contains("javascript:"), "{rendered}");
        assert!(rendered.contains("click"), "{rendered}");
    }

    #[test]
    fn markdown_renders() {
        assert_eq!(
            render("**Cut** the [intro](https://example.com)?"),
            "<p><strong>Cut</strong> the <a href=\"https://example.com\" rel=\"noopener noreferrer nofollow\">intro</a>?</p>\n"
        );
    }
}
