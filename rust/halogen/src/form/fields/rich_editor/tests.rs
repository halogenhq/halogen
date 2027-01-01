use laravel::validation::ValidationError;
use laravel::view::Html;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::sanitize::{DEFAULT_RULES, attachment_ids, detach, sanitize, text_length, text_of};
use super::*;
use crate::action::Input;
use crate::form::Form;
use crate::form::{FormComponentSpec, Operation};
use crate::i18n::Label;
use crate::i18n::tests::localized as application;
use crate::model_column::fixtures::Post;
use crate::ready::ready;
use crate::rich_content::CustomBlock;
use crate::rich_content::tests::Quote;

fn schema<V: 'static>(field: RichEditor<Post, V>) -> Value {
    serde_json::to_value(field.spec.to_schema()).unwrap()
}

fn html(value: &str) -> Value {
    sanitize(
        ContentFormat::Html,
        &DEFAULT_RULES,
        true,
        Value::String(value.to_owned()),
    )
}

#[test]
fn a_collaborative_editor_says_so_and_its_content_knows_it() {
    assert!(schema(RichEditor::new(Post::BODY)).get("collaborative").is_none());
    let editor = RichEditor::new(Post::CONTENT).collaborative();
    let content = editor.spec.field.upload().and_then(Upload::content).cloned().unwrap();
    assert!(content.is_collaborative());
    assert_eq!(schema(editor)["collaborative"], json!(true));
}

#[test]
fn an_editor_describes_its_toolbar_and_attachments() {
    let body = schema(RichEditor::new(Post::BODY));
    assert_eq!(body["component"], json!("RichEditor"));
    assert_eq!(body["nullable"], json!(true));
    assert!(body.get("json").is_none());
    assert_eq!(body["toolbarButtons"][0][0], json!("bold"));
    assert_eq!(body["fileAttachmentsAcceptedFileTypes"], json!(ACCEPTED_FILE_TYPES));
    assert_eq!(body["fileAttachmentsMaxSize"], json!(MAX_SIZE_KB));
    assert!(body.get("disk").is_none(), "the disk stays on the server");

    let content = schema(
        RichEditor::new(Post::CONTENT)
            .toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Link], &[RichEditorTool::Undo]])
            .without_toolbar_buttons(&[RichEditorTool::Undo])
            .file_attachments_accepted_file_types(["image/png"])
            .file_attachments_max_size(512),
    );
    assert_eq!(content["json"], json!(true));
    assert_eq!(content["toolbarButtons"], json!([["bold", "link"]]));
    assert_eq!(content["fileAttachmentsAcceptedFileTypes"], json!(["image/png"]));
    assert_eq!(content["fileAttachmentsMaxSize"], json!(512));
}

#[test]
fn an_editor_uploads_its_attachments_as_rich_content() {
    let editor = RichEditor::new(Post::TITLE)
        .file_attachments_disk("public")
        .file_attachments_directory("/attachments/");
    let upload = editor.spec.field.upload().expect("an editor uploads its attachments");
    assert_eq!(
        upload.content.as_ref().map(|content| content.format),
        Some(ContentFormat::Html)
    );
    assert!(upload.storage.is_public());
    assert_eq!(upload.directory, "attachments");
    assert!(!editor.spec.field.is_nullable());
}

#[test]
fn html_keeps_only_what_the_editor_writes() {
    assert_eq!(
        html(r#"<p>Hi<script>alert(1)</script></p><img src="x.png" onerror="alert(1)"><style>p{}</style>"#),
        json!(r#"<p>Hi</p><img src="x.png">"#)
    );
    assert_eq!(
        html(r#"<h2 style="text-align: center; position: fixed" onclick="x()">Title</h2>"#),
        json!(r#"<h2 style="text-align:center">Title</h2>"#)
    );
    assert_eq!(
        html(
            r#"<p><a href="javascript:alert(1)" target="_top">a</a> <a href="https://halogen.rs" target="_blank">b</a></p>"#
        ),
        json!(
            r#"<p><a rel="noopener noreferrer">a</a> <a href="https://halogen.rs" target="_blank" rel="noopener noreferrer">b</a></p>"#
        )
    );
    assert_eq!(
        html(r#"<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code></p>"#),
        json!(r#"<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code></p>"#)
    );
    assert_eq!(
        html(r#"<iframe src="https://evil.test"></iframe><p data-x="1" class="y">z</p>"#),
        json!("<p>z</p>")
    );
}

#[test]
fn an_empty_editor_writes_null_or_an_empty_string() {
    assert_eq!(html("<p></p>"), Value::Null);
    assert_eq!(html("<p> &nbsp; </p><script>x</script>"), Value::Null);
    assert_eq!(
        html("<p><img data-id=\"a.png\"></p>"),
        json!("<p><img data-id=\"a.png\"></p>")
    );
    assert_eq!(html("<hr>"), json!("<hr>"));
    assert_eq!(
        sanitize(ContentFormat::Html, &DEFAULT_RULES, false, json!("<p></p>")),
        json!(""),
        "a text column that doesn't take null"
    );
    assert_eq!(
        sanitize(ContentFormat::Html, &DEFAULT_RULES, true, Value::Null),
        Value::Null
    );
    assert_eq!(
        sanitize(ContentFormat::Html, &DEFAULT_RULES, true, json!(7)),
        json!(7),
        "the write rejects it"
    );
}

#[test]
fn html_attachments_take_their_paths_and_urls() {
    let content = json!(concat!(
        r#"<p><img src="blob:x" data-id="token" alt="a &quot;b&quot; &lt;img data-id=&quot;c&quot;&gt;">"#,
        r#"<img data-id="stored.png" src="https://old.test/stored.png"><img data-id="forged">"#,
        r#"<img src="https://elsewhere.test/a.png"></p>"#,
    ));
    let content = sanitize(ContentFormat::Html, &DEFAULT_RULES, true, content);
    assert_eq!(
        attachment_ids(ContentFormat::Html, &DEFAULT_RULES, &content),
        ["token", "stored.png", "forged"]
    );
    let mut attached = content.clone();
    attach(ContentFormat::Html, &DEFAULT_RULES, &mut attached, |id| match id {
        "token" => Some((
            "attachments/new.png".into(),
            Some("https://cdn.test/new.png?a=1&b=2".into()),
        )),
        "stored.png" => Some(("stored.png".into(), None)),
        _ => None,
    });
    assert_eq!(
        attached,
        json!(concat!(
            r#"<p><img alt="a &quot;b&quot; &lt;img data-id=&quot;c&quot;&gt;" src="https://cdn.test/new.png?a=1&amp;b=2" data-id="attachments/new.png">"#,
            r#"<img data-id="stored.png"><img>"#,
            r#"<img src="https://elsewhere.test/a.png"></p>"#,
        ))
    );
    assert_eq!(
        attachment_ids(ContentFormat::Html, &DEFAULT_RULES, &attached),
        ["attachments/new.png", "stored.png"]
    );
}

#[test]
fn json_keeps_only_what_the_editor_writes() {
    let document = json!({
        "type": "doc",
        "content": [
            { "type": "heading", "attrs": { "level": 2, "textAlign": "center", "onclick": "x()" }, "content": [
                { "type": "text", "text": "Title", "marks": [{ "type": "bold" }, { "type": "comment" }] },
            ] },
            { "type": "paragraph", "attrs": { "textAlign": "url(x)" }, "content": [
                { "type": "text", "text": "bad", "marks": [{ "type": "link", "attrs": { "href": "javascript:alert(1)" } }] },
                { "type": "text", "text": "good", "marks": [{ "type": "link", "attrs": { "href": "/posts", "target": "_blank", "rel": "x" } }] },
                { "type": "image", "attrs": { "src": "data:text/html,x", "id": "token", "onerror": "x()" } },
            ] },
            { "type": "iframe", "attrs": { "src": "https://evil.test" } },
            { "type": "heading", "attrs": { "level": 7 }, "content": [{ "type": "text", "text": "Deep" }] },
        ],
    });
    assert_eq!(
        sanitize(ContentFormat::Json, &DEFAULT_RULES, true, document),
        json!({
            "type": "doc",
            "content": [
                { "type": "heading", "attrs": { "textAlign": "center", "level": 2 }, "content": [
                    { "type": "text", "text": "Title", "marks": [{ "type": "bold" }] },
                ] },
                { "type": "paragraph", "content": [
                    { "type": "text", "text": "bad" },
                    { "type": "text", "text": "good", "marks": [{ "type": "link", "attrs": { "href": "/posts", "target": "_blank" } }] },
                    { "type": "image", "attrs": { "id": "token" } },
                ] },
                { "type": "heading", "content": [{ "type": "text", "text": "Deep" }] },
            ],
        })
    );
}

#[test]
fn a_json_document_is_reset_when_it_is_empty_too_deep_or_not_a_document() {
    let empty = json!({ "type": "doc", "content": [{ "type": "paragraph" }] });
    assert_eq!(sanitize(ContentFormat::Json, &DEFAULT_RULES, false, empty), Value::Null);
    assert_eq!(
        sanitize(ContentFormat::Json, &DEFAULT_RULES, true, json!("<p>x</p>")),
        Value::Null
    );
    let mut deep = json!({ "type": "text", "text": "deep" });
    for _ in 0..MAX_DEPTH {
        deep = json!({ "type": "blockquote", "content": [deep] });
    }
    let document = json!({ "type": "doc", "content": [deep] });
    assert_eq!(
        sanitize(ContentFormat::Json, &DEFAULT_RULES, true, document),
        Value::Null,
        "the text is too deep"
    );
}

#[test]
fn a_detached_text_keeps_the_images_that_hold_no_file() {
    let mut html =
        json!(r#"<p>a<img src="https://cdn.test/a.png" data-id="posts/a.png"></p><img src="https://cdn.test/x.png">"#);
    detach(ContentFormat::Html, &DEFAULT_RULES, &mut html);
    assert_eq!(html, r#"<p>a</p><img src="https://cdn.test/x.png">"#);
    let mut document = json!({ "type": "doc", "content": [
        { "type": "paragraph", "content": [
            { "type": "text", "text": "a" },
            { "type": "image", "attrs": { "id": "posts/a.png" } },
        ] },
        { "type": "image", "attrs": { "src": "https://cdn.test/x.png" } },
    ] });
    detach(ContentFormat::Json, &DEFAULT_RULES, &mut document);
    assert_eq!(
        document["content"],
        json!([
            { "type": "paragraph", "content": [{ "type": "text", "text": "a" }] },
            { "type": "image", "attrs": { "src": "https://cdn.test/x.png" } },
        ])
    );
}

#[test]
fn json_attachments_take_their_paths_and_urls() {
    let mut document = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [
        { "type": "image", "attrs": { "id": "token", "src": "blob:x", "alt": "A" } },
        { "type": "image", "attrs": { "id": "stored.png", "src": "https://old.test/stored.png" } },
        { "type": "image", "attrs": { "id": "forged" } },
    ] }] });
    assert_eq!(
        attachment_ids(ContentFormat::Json, &DEFAULT_RULES, &document),
        ["token", "stored.png", "forged"]
    );
    attach(ContentFormat::Json, &DEFAULT_RULES, &mut document, |id| match id {
        "token" => Some(("attachments/new.png".into(), Some("https://cdn.test/new.png".into()))),
        "stored.png" => Some(("stored.png".into(), None)),
        _ => None,
    });
    assert_eq!(
        document["content"][0]["content"],
        json!([
            { "type": "image", "attrs": { "src": "https://cdn.test/new.png", "alt": "A", "id": "attachments/new.png" } },
            { "type": "image", "attrs": { "id": "stored.png" } },
            { "type": "image", "attrs": {} },
        ])
    );
}

struct Callouts;

impl RichEditorExtension for Callouts {
    const NAME: &'static str = "callouts";
    const ELEMENTS: Allowed = &[("aside", &["data-tone"])];
    const NODES: Allowed = &[("callout", &["tone"])];
    const MARKS: Allowed = &[("keyword", &[])];
}

fn rules_of<V>(editor: &RichEditor<Post, V>) -> std::sync::RwLockReadGuard<'_, Rules> {
    editor.spec.rules.read().unwrap()
}

#[test]
fn an_editor_describes_its_dropdowns_floating_toolbars_heights_and_colors() {
    use RichEditorTool::*;
    let content = schema(
        RichEditor::new(Post::BODY)
            .toolbar_buttons::<ToolbarItem>(&[
                &[Bold.into(), TextColor.into()],
                &[ToolbarButtonGroup::new("Heading", [H2, H3, H4])
                    .textual_buttons()
                    .into()],
            ])
            .without_toolbar_buttons(&[H4])
            .floating_toolbars([(RichEditorNode::Table, &[TableAddRowAfter, TableDelete][..])])
            .min_height("12rem")
            .max_height("40rem")
            .resizable_images()
            .without_sticky_toolbar()
            .link_protocols(["ftp"])
            .extension::<Callouts>(),
    );
    assert_eq!(
        content["toolbarButtons"],
        json!([["bold", "textColor"], [{ "label": "Heading", "tools": ["h2", "h3"], "textualButtons": true }]])
    );
    assert_eq!(
        content["floatingToolbars"],
        json!({ "table": ["tableAddRowAfter", "tableDelete"] })
    );
    assert_eq!(content["textColors"].as_array().map(Vec::len), Some(8), "the defaults");
    assert_eq!(
        content["textColors"][0],
        json!({ "name": "red", "color": "#dc2626", "darkColor": "#f87171" })
    );
    assert_eq!(
        (&content["minHeight"], &content["maxHeight"]),
        (&json!("12rem"), &json!("40rem"))
    );
    assert_eq!(
        (&content["resizableImages"], &content["withoutStickyToolbar"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(
        (&content["linkProtocols"], &content["extensions"]),
        (&json!(["ftp"]), &json!(["callouts"]))
    );

    let plain = schema(RichEditor::new(Post::BODY));
    for absent in ["textColors", "floatingToolbars", "withoutStickyToolbar", "extensions"] {
        assert!(plain.get(absent).is_none(), "{absent}");
    }
}

#[test]
#[should_panic(expected = "`javascript` isn't a link protocol that a rich editor takes")]
fn a_link_protocol_that_runs_script_fails_the_boot() {
    let _ = RichEditor::new(Post::BODY).link_protocols(["javascript"]);
}

#[test]
fn html_keeps_the_tables_sections_grids_and_marks_that_the_editor_writes() {
    assert_eq!(
        html(concat!(
            r#"<h4 onclick="x()">A</h4><h5>B</h5><h6>C</h6>"#,
            r#"<p><mark style="background: url(x)">m</mark><small class="x">s</small></p>"#,
            r#"<div class="lead other" onmouseover="x()"><p>Lead</p></div>"#,
            r#"<table style="min-width: 75px; background-image: url(x)" onclick="x()"><colgroup><col style="min-width: 25px"></colgroup>"#,
            r#"<tbody><tr><th colspan="2" rowspan="1" colwidth="100" scope="x"><p>H</p></th></tr>"#,
            r#"<tr><td onclick="x()"><p>D</p></td></tr></tbody></table>"#,
            r#"<details open ontoggle="x()"><summary onclick="x()">Q</summary><div data-type="detailsContent" data-x="1"><p>A</p></div></details>"#,
            r#"<div data-type="grid" data-cols="2"><div data-type="gridColumn"><p>1</p></div><div data-type="evil"><p>2</p></div></div>"#,
            r#"<div data-cols="13"><p>3</p></div>"#,
        )),
        json!(concat!(
            "<h4>A</h4><h5>B</h5><h6>C</h6>",
            "<p><mark>m</mark><small>s</small></p>",
            r#"<div class="lead"><p>Lead</p></div>"#,
            r#"<table style="min-width:75px"><colgroup><col style="min-width:25px"></colgroup>"#,
            r#"<tbody><tr><th colspan="2" rowspan="1" colwidth="100"><p>H</p></th></tr>"#,
            "<tr><td><p>D</p></td></tr></tbody></table>",
            r#"<details><summary>Q</summary><div data-type="detailsContent"><p>A</p></div></details>"#,
            r#"<div data-type="grid" data-cols="2"><div data-type="gridColumn"><p>1</p></div><div><p>2</p></div></div>"#,
            "<div><p>3</p></div>",
        ))
    );
}

#[test]
fn html_keeps_the_editors_own_colors_protocols_and_extensions() {
    use RichEditorTool::*;
    let editor = RichEditor::new(Post::BODY)
        .toolbar_buttons(&[&[TextColor]])
        .text_colors([super::TextColor::new("brand", "Brand", "#0369a1").dark("#7dd3fc")])
        .link_protocols(["ftp"])
        .extension::<Callouts>();
    let content = json!(concat!(
        r#"<p><span data-color="brand" style="color: light-dark(#0369a1, #7dd3fc); position: fixed">a</span>"#,
        r#"<span data-color="red">b</span><a href="ftp://files.test/a">c</a></p>"#,
        r#"<aside data-tone="info" data-x="1" onclick="x()"><p>d</p></aside>"#,
    ));
    assert_eq!(
        sanitize(ContentFormat::Html, &rules_of(&editor), true, content.clone()),
        json!(concat!(
            r#"<p><span data-color="brand" style="color:light-dark(#0369a1, #7dd3fc)">a</span>"#,
            r#"<span>b</span><a href="ftp://files.test/a" rel="noopener noreferrer">c</a></p>"#,
            r#"<aside data-tone="info"><p>d</p></aside>"#,
        ))
    );
    assert_eq!(
        html(content.as_str().unwrap()),
        json!(concat!(
            r#"<p><span style="color:light-dark(#0369a1, #7dd3fc)">a</span><span>b</span>"#,
            r#"<a rel="noopener noreferrer">c</a></p><p>d</p>"#,
        )),
        "an editor without them"
    );
}

#[test]
fn json_keeps_the_tables_sections_grids_and_marks_that_the_editor_writes() {
    use RichEditorTool::*;
    let editor = RichEditor::new(Post::CONTENT)
        .toolbar_buttons(&[&[TextColor]])
        .text_colors([super::TextColor::new("brand", "Brand", "#0369a1")])
        .extension::<Callouts>();
    let text = |text: &str| json!({ "type": "text", "text": text });
    let document = json!({ "type": "doc", "content": [
        { "type": "heading", "attrs": { "level": 6 }, "content": [text("Six")] },
        { "type": "lead", "attrs": { "class": "x" }, "content": [{ "type": "paragraph", "content": [text("Lead")] }] },
        { "type": "table", "attrs": { "style": "x" }, "content": [{ "type": "tableRow", "content": [
            { "type": "tableHeader", "attrs": { "colspan": 2, "rowspan": 0, "colwidth": [100, 120], "onclick": "x()" }, "content": [text("H")] },
            { "type": "tableCell", "attrs": { "colwidth": ["x"] }, "content": [text("D")] },
        ] }] },
        { "type": "details", "attrs": { "open": true }, "content": [
            { "type": "detailsSummary", "content": [text("Q")] },
            { "type": "detailsContent", "content": [{ "type": "paragraph", "content": [text("A")] }] },
        ] },
        { "type": "grid", "attrs": { "cols": 13 }, "content": [{ "type": "gridColumn", "content": [text("G")] }] },
        { "type": "paragraph", "content": [
            { "type": "text", "text": "marked", "marks": [
                { "type": "highlight", "attrs": { "color": "red" } },
                { "type": "small" },
                { "type": "textColor", "attrs": { "data-color": "brand" } },
                { "type": "textColor", "attrs": { "data-color": "red" } },
                { "type": "keyword", "attrs": { "x": 1 } },
            ] },
            { "type": "image", "attrs": { "id": "a.png", "width": 320, "height": "x" } },
        ] },
        { "type": "callout", "attrs": { "tone": "info", "onclick": "x()" }, "content": [text("C")] },
        { "type": "iframe", "content": [text("I")] },
    ] });
    assert_eq!(
        sanitize(ContentFormat::Json, &rules_of(&editor), true, document),
        json!({ "type": "doc", "content": [
            { "type": "heading", "attrs": { "level": 6 }, "content": [text("Six")] },
            { "type": "lead", "content": [{ "type": "paragraph", "content": [text("Lead")] }] },
            { "type": "table", "content": [{ "type": "tableRow", "content": [
                { "type": "tableHeader", "attrs": { "colspan": 2, "colwidth": [100, 120] }, "content": [text("H")] },
                { "type": "tableCell", "content": [text("D")] },
            ] }] },
            { "type": "details", "content": [
                { "type": "detailsSummary", "content": [text("Q")] },
                { "type": "detailsContent", "content": [{ "type": "paragraph", "content": [text("A")] }] },
            ] },
            { "type": "grid", "content": [{ "type": "gridColumn", "content": [text("G")] }] },
            { "type": "paragraph", "content": [
                { "type": "text", "text": "marked", "marks": [
                    { "type": "highlight" },
                    { "type": "small" },
                    { "type": "textColor", "attrs": { "data-color": "brand" } },
                    { "type": "keyword" },
                ] },
                { "type": "image", "attrs": { "id": "a.png", "width": 320 } },
            ] },
            { "type": "callout", "attrs": { "tone": "info" }, "content": [text("C")] },
        ] })
    );
}

fn content_rules() -> Rules {
    let mut rules = Rules {
        mentions: true,
        merge_tags: vec!["first_name".to_owned()],
        ..Rules::default()
    };
    rules.add_block::<Quote>();
    rules
}

#[test]
fn html_keeps_only_the_blocks_mentions_and_merge_tags_it_declares() {
    let content = concat!(
        r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;,&quot;x&quot;:1}" onclick="x()"></div>"#,
        r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;year&quot;:1}"></div>"#,
        r#"<div data-type="customBlock" data-id="video" data-config="{}"></div>"#,
        r#"<p><span data-type="mention" data-id="7" data-label="Ann" data-mention-suggestion-char="@">@Ann</span> "#,
        r#"<span data-type="mergeTag" data-id="first_name">{{ First name }}</span> "#,
        r#"<span data-type="mergeTag" data-id="password">{{ password }}</span></p>"#,
    );
    assert_eq!(
        sanitize(ContentFormat::Html, &content_rules(), true, json!(content)),
        json!(concat!(
            r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;,&quot;year&quot;:null}"></div>"#,
            r#"<p><span data-type="mention" data-id="7" data-label="Ann" data-mention-suggestion-char="@">@Ann</span> "#,
            r#"<span data-type="mergeTag" data-id="first_name">{{ First name }}</span> "#,
            r#"<span>{{ password }}</span></p>"#,
        ))
    );
    assert_eq!(
        html(content),
        json!("<p><span>@Ann</span> <span>{{ First name }}</span> <span>{{ password }}</span></p>"),
        "an editor that declares none keeps none, and drops the blocks"
    );
    assert_eq!(
        sanitize(
            ContentFormat::Html,
            &content_rules(),
            true,
            json!(
                r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;}"></div>"#
            )
        ),
        json!(
            r#"<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;,&quot;year&quot;:null}"></div>"#
        ),
        "a block alone is content"
    );
}

#[test]
fn json_keeps_only_the_blocks_mentions_and_merge_tags_it_declares() {
    let document = json!({ "type": "doc", "content": [
        { "type": "customBlock", "attrs": { "id": "quote", "config": { "source": "Ada", "x": 1 } } },
        { "type": "customBlock", "attrs": { "id": "quote", "config": { "year": 1 } } },
        { "type": "customBlock", "attrs": { "id": "video", "config": {} } },
        { "type": "paragraph", "content": [
            { "type": "mention", "attrs": { "id": 7, "label": "Ann", "mentionSuggestionChar": "@", "x": 1 } },
            { "type": "mergeTag", "attrs": { "id": "first_name" } },
            { "type": "mergeTag", "attrs": { "id": "password" } },
        ] },
    ] });
    assert_eq!(
        sanitize(ContentFormat::Json, &content_rules(), true, document.clone()),
        json!({ "type": "doc", "content": [
            { "type": "customBlock", "attrs": { "id": "quote", "config": { "source": "Ada", "year": null } } },
            { "type": "paragraph", "content": [
                { "type": "mention", "attrs": { "id": "7", "label": "Ann", "mentionSuggestionChar": "@" } },
                { "type": "mergeTag", "attrs": { "id": "first_name" } },
            ] },
        ] })
    );
    assert_eq!(
        sanitize(ContentFormat::Json, &DEFAULT_RULES, true, document),
        Value::Null,
        "an editor that declares none keeps none"
    );
}

#[test]
fn an_editor_describes_its_blocks_mentions_and_merge_tags() {
    #[derive(Serialize)]
    #[serde(rename_all = "snake_case")]
    enum Tag {
        FirstName,
    }
    let content = schema(
        RichEditor::new(Post::BODY)
            .custom_block::<Quote>()
            .custom_block::<Quote>()
            .mentions(Mentions::<Post>::new(Post::TITLE))
            .merge_tags([(Tag::FirstName, "First name")]),
    );
    assert_eq!(content["customBlocks"], json!([{ "id": "quote", "label": "Quote" }]));
    assert_eq!(content["mentions"], json!(true));
    assert_eq!(
        content["mergeTags"],
        json!([{ "name": "first_name", "label": "First name" }])
    );
    assert!(schema(RichEditor::new(Post::BODY)).get("mentions").is_none());
}

#[derive(Serialize, Deserialize)]
struct Agenda {
    day: String,
}

impl Input for Agenda {}

impl CustomBlock for Agenda {
    const ID: &'static str = "agenda";

    fn label() -> Label {
        "Calendar".into()
    }

    async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
        Ok(form)
    }

    async fn render(&self) -> laravel::Result<Html> {
        Ok(Html::raw(escape(&self.day)))
    }
}

#[test]
fn the_words_of_html_have_a_line_for_each_block_and_no_address() {
    let html = concat!(
        r#"<h2>Night train</h2><p>Ask <a href="https://desk.example.com/x">the desk</a> &amp; wait.<br>Then go.</p>"#,
        r#"<ul><li><p>One</p></li></ul><img src="https://x.example.com/a.png">"#,
    );
    assert_eq!(text_of(html), "Night train\nAsk the desk & wait.\nThen go.\nOne");
    assert_eq!(text_of("&lt;b&gt; is bold"), "<b> is bold");
}

#[laravel::test(app = application)]
fn a_custom_blocks_label_reads_in_the_requests_locale(_app: laravel::Application) {
    let editor = || {
        RichEditor::new(Post::BODY)
            .custom_block::<Agenda>()
            .custom_block::<Quote>()
    };
    assert_eq!(
        schema(editor())["customBlocks"],
        json!([{ "id": "agenda", "label": "Calendar" }, { "id": "quote", "label": "Quote" }])
    );
    crate::i18n::set_locale("vi");
    assert_eq!(
        schema(editor())["customBlocks"],
        json!([{ "id": "agenda", "label": "Lịch" }, { "id": "quote", "label": "Quote" }])
    );
}

#[test]
fn the_length_of_content_is_that_of_its_text() {
    let vectors: Value = serde_json::from_str(include_str!(
        "../../../../../../conformance/vectors/rich-text-lengths.json"
    ))
    .unwrap();
    let rules = Rules {
        mentions: true,
        every_merge_tag: true,
        ..Rules::default()
    };
    for case in vectors["cases"].as_array().unwrap() {
        let length = |format, content: &Value| text_length(&sanitize(format, &rules, true, content.clone())) as u64;
        let (name, expected) = (&case["name"], case["length"].as_u64().unwrap());
        assert_eq!(length(ContentFormat::Html, &case["html"]), expected, "{name} in HTML");
        if let Some(document) = case.get("document") {
            assert_eq!(length(ContentFormat::Json, document), expected, "{name} in JSON");
        }
    }
}

#[test]
fn an_image_keeps_its_caption_and_nothing_hostile_in_it() {
    let vectors: Value = serde_json::from_str(include_str!(
        "../../../../../../conformance/vectors/rich-text-captions.json"
    ))
    .unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let name = &case["name"];
        for (format, given, kept, detached) in [
            (ContentFormat::Html, "html", "keptHtml", "detachedHtml"),
            (ContentFormat::Json, "document", "keptDocument", "detachedDocument"),
        ] {
            let Some(content) = case.get(given) else {
                continue;
            };
            let clean = sanitize(format, &DEFAULT_RULES, true, content.clone());
            assert_eq!(&clean, case.get(kept).unwrap_or(content), "{name}, in {given}");
            if let Some(expected) = case.get(detached) {
                let mut left = clean;
                detach(format, &DEFAULT_RULES, &mut left);
                assert_eq!(&left, expected, "{name}, without its files in {given}");
            }
        }
        if let Some(text) = case.get("text") {
            assert_eq!(text_of(case["html"].as_str().unwrap()), *text, "{name}, as text");
        }
    }
}

#[test]
fn an_extension_that_declares_a_figure_keeps_its_attributes() {
    struct Wide;
    impl RichEditorExtension for Wide {
        const NAME: &'static str = "wide";
        const ELEMENTS: Allowed = &[("figure", &["data-width"])];
        const NODES: Allowed = &[("figure", &["width"])];
    }
    let editor = RichEditor::new(Post::BODY).extension::<Wide>();
    let rules = rules_of(&editor);
    for (format, content) in [
        (
            ContentFormat::Html,
            json!(r#"<figure data-width="full"><img src="/a.png"></figure>"#),
        ),
        (
            ContentFormat::Json,
            json!({ "type": "doc", "content": [
                { "type": "figure", "attrs": { "width": "full" }, "content": [{ "type": "image", "attrs": { "src": "/a.png" } }] },
            ] }),
        ),
    ] {
        assert_eq!(sanitize(format, &rules, true, content.clone()), content);
    }
}

#[test]
fn a_length_limit_refuses_the_text_and_not_the_markup() {
    let form = Form::<Post>::new().components((RichEditor::new(Post::BODY).min_length(3).max_length(5),));
    let errors = |body: &str| {
        let input = serde_json::Map::from_iter([("body".to_owned(), json!(body))]);
        let rules = form
            .spec
            .rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
        match ready(rules.validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    };
    let none: Vec<String> = Vec::new();
    assert_eq!(errors("<p><strong>Hello</strong><script>ignored()</script></p>"), none);
    assert_eq!(errors("<p></p>"), none, "an empty editor has nothing to measure");
    assert_eq!(
        errors("<p>Hello!</p>"),
        ["The body field must not be greater than 5 characters."]
    );
    assert_eq!(errors("<p>Hi</p>"), ["The body field must be at least 3 characters."]);

    let field = form.fields().next().unwrap();
    let described = field.json_schema().to_value();
    assert_eq!(
        described["description"],
        json!(
            "Between 3 and 5 characters of text, without the markup. Images can't be attached here: attach them in the \
             panel."
        )
    );
    assert!(
        described.get("maxLength").is_none(),
        "the markup makes the value longer"
    );
    let sent = schema(RichEditor::new(Post::BODY).min_length(3).max_length(5));
    assert_eq!((&sent["minLength"], &sent["maxLength"]), (&json!(3), &json!(5)));
}
