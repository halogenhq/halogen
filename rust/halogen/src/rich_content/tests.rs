use serde::{Deserialize, Serialize};
use serde_json::json;

use super::*;
use crate::form::fields::rich_editor::escape;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Quote {
    pub(crate) source: String,
    #[serde(default)]
    pub(crate) year: Option<u16>,
}

impl Input for Quote {}

impl CustomBlock for Quote {
    const ID: &'static str = "quote";

    fn label() -> Label {
        "Quote".into()
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        Ok(form)
    }

    async fn render(&self) -> laravel::Result<Html> {
        Ok(Html::raw(format!("<aside>{}</aside>", escape(&self.source))))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Tag {
    FirstName,
}

#[laravel::test]
async fn blocks_and_merge_tags_render_as_the_application_writes_them() {
    let content = concat!(
        r#"<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span>, "#,
        r#"<span data-type="mergeTag" data-id="last_name">{{ last_name }}</span> "#,
        r#"<span data-type="mention" data-id="7" data-label="Ann" data-mention-suggestion-char="@">@Ann</span></p>"#,
        r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;<Ada>&quot;}"></div>"#,
        r#"<div data-type="customBlock" data-id="other" data-config="{}"><p>dropped</p></div>"#,
        r#"<script>alert(1)</script>"#,
    )
    .to_owned();
    let html = render(&content)
        .custom_block::<Quote>()
        .merge_tags_with(|tag: Tag| match tag {
            Tag::FirstName => "Bao & co",
        })
        .to_html()
        .await
        .unwrap();
    assert_eq!(
        html.as_str(),
        concat!(
            r#"<p>Hi Bao &amp; co, {{ last_name }} "#,
            r#"<span data-type="mention" data-id="7" data-label="Ann" data-mention-suggestion-char="@">@Ann</span></p>"#,
            r#"<aside>&lt;Ada&gt;</aside>"#,
        )
    );
}

#[test]
fn a_merge_tag_takes_html_of_the_applications_own_and_renders_at_once() {
    let content = concat!(
        r#"<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span></p>"#,
        r#"<p><span data-type="mergeTag" data-id="items">{{ Items }}</span></p>"#,
    );
    let html = render(content)
        .merge_tags_with(|name: String| -> MergeTagValue {
            match name.as_str() {
                "items" => Html::raw("<strong>2 &times; Hat</strong>").into(),
                _ => "<b>Ann</b>".into(),
            }
        })
        .to_html_sync()
        .unwrap();
    assert_eq!(
        html.as_str(),
        "<p>Hi &lt;b&gt;Ann&lt;/b&gt;</p><p><strong>2 &times; Hat</strong></p>"
    );
}

#[test]
fn what_waits_for_its_html_does_not_render_at_once() {
    #[derive(Debug, Serialize, Deserialize)]
    struct Waiting {}

    impl Input for Waiting {}

    impl CustomBlock for Waiting {
        const ID: &'static str = "waiting";

        fn label() -> Label {
            "Waiting".into()
        }

        async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
            Ok(form)
        }

        async fn render(&self) -> laravel::Result<Html> {
            std::future::pending().await
        }
    }

    let content = r#"<div data-type="customBlock" data-id="waiting" data-config="{}"></div>"#;
    let error = render(content).custom_block::<Waiting>().to_html_sync().unwrap_err();
    assert!(error.to_string().contains("to_html().await"), "{error}");
    let quote =
        r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;}"></div>"#;
    let html = render(quote).custom_block::<Quote>().to_html_sync().unwrap();
    assert_eq!(html.as_str(), "<aside>Ada</aside>");
}

#[laravel::test]
async fn a_json_document_renders_as_its_html() {
    let document = json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "level": 2, "textAlign": "center" }, "content": [
            { "type": "text", "text": "A <title>", "marks": [{ "type": "bold" }, { "type": "link", "attrs": { "href": "/x" } }] },
        ] },
        { "type": "paragraph", "content": [
            { "type": "text", "text": "red", "marks": [{ "type": "textColor", "attrs": { "data-color": "red" } }] },
            { "type": "mergeTag", "attrs": { "id": "first_name" } },
            { "type": "mention", "attrs": { "id": 7, "label": "Ann" } },
        ] },
        { "type": "customBlock", "attrs": { "id": "quote", "config": { "source": "Ada", "year": 1843 } } },
        { "type": "bulletList", "content": [{ "type": "listItem", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "one" }] }] }] },
        { "type": "figure", "content": [
            { "type": "image", "attrs": { "src": "/a.png", "alt": "Chairs" } },
            { "type": "figcaption", "content": [{ "type": "text", "text": "The room" }] },
        ] },
    ] });
    let html = render(&document).custom_block::<Quote>().to_html().await.unwrap();
    assert_eq!(
        html.as_str(),
        concat!(
            r#"<h2 style="text-align:center"><strong><a href="/x" rel="noopener noreferrer">A &lt;title&gt;</a></strong></h2>"#,
            r#"<p><span data-color="red" style="color:light-dark(#dc2626, #f87171)">red</span>{{ first_name }}"#,
            r#"<span data-type="mention" data-id="7" data-label="Ann" data-mention-suggestion-char="@">@Ann</span></p>"#,
            r#"<aside>Ada</aside>"#,
            r#"<ul><li><p>one</p></li></ul>"#,
            r#"<figure><img src="/a.png" alt="Chairs"><figcaption>The room</figcaption></figure>"#,
        )
    );
}

#[laravel::test]
async fn nothing_renders_as_nothing() {
    assert_eq!(render(&None::<String>).to_html().await.unwrap().as_str(), "");
    assert_eq!(render(&Value::Null).to_html().await.unwrap().as_str(), "");
}

#[test]
fn a_block_keeps_only_a_config_that_decodes_into_it() {
    let block = Block::<Quote>::new();
    assert_eq!(
        block.config(&json!({ "source": "Ada", "extra": 1 })),
        Some(json!({ "source": "Ada", "year": null }))
    );
    assert_eq!(block.config(&json!({ "year": 1843 })), None);
    assert_eq!(block.config(&json!("Ada")), None);
}
