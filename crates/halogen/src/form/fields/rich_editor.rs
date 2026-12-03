use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use ammonia::Builder;
use ammonia::url::{ParseError, Url};
use serde_json::{Map, Value, json};

use super::file_upload::{FileRules, FileStorage, FileVisibility, Upload};
use crate::form::{Field, field};
use crate::model_column::{ModelColumn, RichContent};
use crate::schema::{self, RichEditorTool};

/// The toolbar of a rich editor that sets none, as Filament's without its table.
const DEFAULT_TOOLBAR: &[&[RichEditorTool]] = {
    use RichEditorTool::*;
    &[
        &[Bold, Italic, Underline, Strike, Subscript, Superscript, Link],
        &[H2, H3],
        &[AlignStart, AlignCenter, AlignEnd],
        &[Blockquote, CodeBlock, BulletList, OrderedList],
        &[AttachFiles],
        &[Undo, Redo],
    ]
};

/// The images a rich editor takes by default, as Filament's.
const ACCEPTED_FILE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];
const MAX_SIZE_KB: u32 = 12_288;

/// How deep a JSON document's nodes may nest, as Filament's limit: deeper nodes are dropped.
const MAX_DEPTH: usize = 100;

/// The schemes of the URLs that links and images may have. Relative URLs are allowed too.
const URL_SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

/// The alignments of a paragraph or a heading, as the editor's `text-align` styles them.
const ALIGNMENTS: [&str; 4] = ["start", "center", "end", "justify"];

/// The elements the editor writes, which is all that its HTML keeps.
const TAGS: [&str; 20] = [
    "p",
    "br",
    "h1",
    "h2",
    "h3",
    "strong",
    "em",
    "u",
    "s",
    "sub",
    "sup",
    "code",
    "pre",
    "blockquote",
    "ul",
    "ol",
    "li",
    "a",
    "img",
    "hr",
];

/// The nodes and marks of TipTap's JSON document that the editor writes, which is all that its JSON
/// keeps.
const BLOCKS: [&str; 6] = [
    "doc",
    "blockquote",
    "bulletList",
    "listItem",
    "codeBlock",
    "horizontalRule",
];
const MARKS: [&str; 7] = [
    "bold",
    "italic",
    "underline",
    "strike",
    "code",
    "subscript",
    "superscript",
];

/// How a rich editor's column holds its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContentFormat {
    Html,
    Json,
}

/// A rich text editor, built on TipTap, for a text column, which it writes HTML into, or a
/// `Json<Value>` column, which it writes TipTap's JSON document into.
///
/// The server sanitizes the content of every save against an allow-list of the elements, attributes
/// and URL schemes that the editor writes, so the stored content is safe whatever the browser sends:
/// a `<script>`, an `onerror` attribute or a `javascript:` link is dropped. An empty editor writes
/// `null`, or an empty string to a text column that doesn't take `null`.
///
/// Images attach as a [`FileUpload`](crate::form::FileUpload)'s files upload, and take its tamper
/// protection, which is always on: each image's `data-id` must be a token that this session uploaded
/// for the field, or the path of an image that the record being edited already holds, or the save is
/// a `422`. The save stores each upload on the attachments' disk, and once it commits, deletes the
/// images that the content no longer holds. An image on a public disk keeps its URL in the content;
/// a private one is shown through a signed URL that the edit page makes.
///
/// ```ignore
/// RichEditor::new(Post::body).file_attachments_disk("public").file_attachments_directory("attachments")
/// RichEditor::new(Post::content).toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic]])
/// ```
pub struct RichEditor<M, V> {
    field: Field,
    format: ContentFormat,
    toolbar_buttons: Vec<Vec<RichEditorTool>>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> RichEditor<M, V> {
    /// An editor whose attachments are images of up to 12 MB, stored on the default disk, which is
    /// private, at its root.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: RichContent,
    {
        let format = if V::JSON {
            ContentFormat::Json
        } else {
            ContentFormat::Html
        };
        let mut field = Field::new(column.name(), V::NULLABLE);
        field.set_upload(Upload {
            storage: FileStorage::default(),
            directory: String::new(),
            rules: FileRules {
                image: true,
                accepted_file_types: ACCEPTED_FILE_TYPES.map(String::from).into(),
                max_size: Some(MAX_SIZE_KB),
            },
            content: Some(format),
        });
        let nullable = V::NULLABLE;
        field.add_dehydrate(move |value| sanitize(format, nullable, value));
        Self {
            field,
            format,
            toolbar_buttons: DEFAULT_TOOLBAR.iter().map(|group| group.to_vec()).collect(),
            model: PhantomData,
        }
    }

    /// Sets the toolbar's buttons, in groups, as in
    /// `toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])`.
    pub fn toolbar_buttons(mut self, groups: &[&[RichEditorTool]]) -> Self {
        self.toolbar_buttons = groups.iter().map(|group| group.to_vec()).collect();
        self
    }

    /// Takes `tools` off the toolbar.
    pub fn disable_toolbar_buttons(mut self, tools: &[RichEditorTool]) -> Self {
        for group in &mut self.toolbar_buttons {
            group.retain(|tool| !tools.contains(tool));
        }
        self.toolbar_buttons.retain(|group| !group.is_empty());
        self
    }

    /// Stores the attached images on the disk named `disk`, as `config/filesystems` configures it.
    /// The images of the disk named `public` have public URLs, which the content keeps, and any
    /// other disk's are shown through signed URLs that expire, unless
    /// [`file_attachments_visibility`](Self::file_attachments_visibility) says otherwise.
    pub fn file_attachments_disk(mut self, disk: impl Into<String>) -> Self {
        self.upload_mut().storage.set_disk(disk.into());
        self
    }

    /// Stores the attached images in `directory` of the disk, such as `"attachments"`.
    pub fn file_attachments_directory(mut self, directory: &str) -> Self {
        self.upload_mut().directory = directory.trim_matches('/').to_owned();
        self
    }

    /// Whether the content keeps the images' public URLs, or the editor shows them through signed
    /// URLs that last 30 minutes.
    pub fn file_attachments_visibility(mut self, visibility: FileVisibility) -> Self {
        self.upload_mut().storage.set_visibility(visibility);
        self
    }

    /// Takes only images of these MIME types, which the `mimes` rule checks by the file's content.
    pub fn file_attachments_accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.upload_mut().rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes images of at most `kilobytes` kilobytes of 1,024 bytes. An upload request also stays
    /// under the server's upload limit, 16 MB unless `LimitUploads` raises it.
    pub fn file_attachments_max_size_kb(mut self, kilobytes: u32) -> Self {
        self.upload_mut().rules.max_size = Some(kilobytes);
        self
    }

    fn upload_mut(&mut self) -> &mut Upload {
        self.field.upload_mut().expect("`new` sets the field's upload")
    }

    fn to_builtin(&self) -> schema::RichEditor {
        let rules = self.field.upload().map(Upload::rules).cloned().unwrap_or_default();
        schema::RichEditor {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            json: self.format == ContentFormat::Json,
            toolbar_buttons: self.toolbar_buttons.clone(),
            file_attachments_accepted_file_types: rules.accepted_file_types,
            file_attachments_max_size: rules.max_size,
        }
    }
}

field!(RichEditor<V>);

/// The content a save writes for `value`: sanitized, or for an empty editor, `null`, or an empty
/// string for a text column that doesn't take `null`. A JSON value that isn't a document is reset to
/// an empty one, as Filament resets it, and a non-text HTML value is left for the write to reject.
fn sanitize(format: ContentFormat, nullable: bool, value: Value) -> Value {
    match (format, value) {
        (_, Value::Null) => Value::Null,
        (ContentFormat::Html, Value::String(html)) => {
            let html = HTML.clean(&html).to_string();
            match is_blank_html(&html) {
                true if nullable => Value::Null,
                true => Value::String(String::new()),
                false => Value::String(html),
            }
        }
        (ContentFormat::Html, value) => value,
        (ContentFormat::Json, value) => {
            let document = sanitize_document(&value);
            if is_blank_node(&document) {
                Value::Null
            } else {
                document
            }
        }
    }
}

/// The paths and tokens that the attached images of the content `value` hold in their `data-id`, or
/// in the JSON document, in the `id` of their image nodes.
pub(crate) fn attachment_ids(format: ContentFormat, value: &Value) -> Vec<String> {
    match (format, value) {
        (ContentFormat::Html, Value::String(html)) => {
            let ids = Arc::new(Mutex::new(Vec::new()));
            let found = Arc::clone(&ids);
            let mut builder = html_builder();
            builder.attribute_filter(move |element, attribute, value| {
                if element == "img" && attribute == "data-id" {
                    found
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(value.to_owned());
                }
                Some(value.into())
            });
            builder.clean(html);
            std::mem::take(&mut *ids.lock().unwrap_or_else(PoisonError::into_inner))
        }
        (ContentFormat::Html, _) => Vec::new(),
        (ContentFormat::Json, value) => {
            let mut ids = Vec::new();
            visit_images(value, 0, &mut |attrs| {
                if let Some(Value::String(id)) = attrs.get("id") {
                    ids.push(id.clone());
                }
            });
            ids
        }
    }
}

/// Puts in each attached image of the content `value` the path that `resolve` gives its `data-id`,
/// with its URL in `src`, or without a `src` for a private image, whose URL expires. An image whose
/// `data-id` `resolve` doesn't know loses it, so the content holds no file that the save didn't
/// approve.
pub(crate) fn attach(
    format: ContentFormat,
    value: &mut Value,
    resolve: impl Fn(&str) -> Option<(String, Option<String>)>,
) {
    match (format, value) {
        (ContentFormat::Html, Value::String(html)) => {
            let mut approved = HashSet::new();
            let rewritten = rewrite_images(&HTML.clean(html).to_string(), |attributes| {
                let Some(position) = attributes.iter().position(|(name, _)| name == "data-id") else {
                    return;
                };
                let (_, id) = attributes.remove(position);
                let Some((path, url)) = resolve(&id) else {
                    return;
                };
                attributes.retain(|(name, _)| name != "src");
                if let Some(url) = url {
                    attributes.push(("src".to_owned(), url));
                }
                approved.insert(path.clone());
                attributes.push(("data-id".to_owned(), path));
            });
            // Sanitized once more, keeping only the approved `data-id`s, so that the stored content
            // holds no other file even if the rewrite missed an image.
            let mut builder = html_builder();
            builder.attribute_filter(move |element, attribute, value| match (element, attribute) {
                ("img", "data-id") if !approved.contains(value) => None,
                _ => Some(value.into()),
            });
            *html = builder.clean(&rewritten).to_string();
        }
        (ContentFormat::Html, _) => {}
        (ContentFormat::Json, value) => visit_images_mut(value, 0, &mut |attrs| {
            let Some(Value::String(id)) = attrs.remove("id") else {
                return;
            };
            let Some((path, url)) = resolve(&id) else {
                return;
            };
            match url {
                Some(url) => attrs.insert("src".to_owned(), Value::String(url)),
                None => attrs.remove("src"),
            };
            attrs.insert("id".to_owned(), Value::String(path));
        }),
    }
}

static HTML: LazyLock<Builder<'static>> = LazyLock::new(html_builder);

/// The allow-list of the editor's HTML: its elements, their attributes, `text-align` styles, and
/// links and images whose URLs are relative or have one of [`URL_SCHEMES`]. A `<script>` or a
/// `<style>` is dropped with its content, and links open without access to the page.
fn html_builder() -> Builder<'static> {
    let aligned = || HashSet::from(["style"]);
    let mut builder = Builder::default();
    builder
        .tags(HashSet::from(TAGS))
        .clean_content_tags(HashSet::from(["script", "style"]))
        .tag_attributes(HashMap::from([
            ("a", HashSet::from(["href"])),
            ("img", HashSet::from(["src", "alt", "title", "data-id"])),
            ("ol", HashSet::from(["start"])),
            ("p", aligned()),
            ("h1", aligned()),
            ("h2", aligned()),
            ("h3", aligned()),
        ]))
        .tag_attribute_values(HashMap::from([(
            "a",
            HashMap::from([("target", HashSet::from(["_blank"]))]),
        )]))
        .generic_attributes(HashSet::new())
        .url_schemes(HashSet::from(URL_SCHEMES))
        .link_rel(Some("noopener noreferrer nofollow"))
        .filter_style_properties(HashSet::from(["text-align"]));
    builder
}

/// A tag of HTML that ammonia serialized, from its `<` to its `>`, or the text between two tags.
///
/// Ammonia's serializer escapes `<` and `>` in text and in attribute values, so every `<` starts a
/// tag that the next `>` ends, and it quotes every attribute value with `"`, which it escapes.
enum Piece<'a> {
    Text(&'a str),
    Tag(&'a str),
}

fn pieces(mut html: &str) -> impl Iterator<Item = Piece<'_>> {
    std::iter::from_fn(move || {
        if html.is_empty() {
            return None;
        }
        let end = match html.find('<') {
            Some(0) => html.find('>').map_or(html.len(), |end| end + 1),
            Some(start) => start,
            None => html.len(),
        };
        let (piece, rest) = html.split_at(end);
        html = rest;
        Some(if piece.starts_with('<') {
            Piece::Tag(piece)
        } else {
            Piece::Text(piece)
        })
    })
}

/// Whether the tag is an opening tag of the element `name`.
fn is_tag(tag: &str, name: &str) -> bool {
    tag.strip_prefix('<')
        .and_then(|tag| tag.strip_prefix(name))
        .is_some_and(|rest| rest.starts_with([' ', '>']))
}

/// Whether HTML that ammonia serialized shows nothing: no text but spaces, no image and no rule.
fn is_blank_html(html: &str) -> bool {
    pieces(html).all(|piece| match piece {
        Piece::Text(text) => text.replace("&nbsp;", " ").trim().is_empty(),
        Piece::Tag(tag) => !is_tag(tag, "img") && !is_tag(tag, "hr"),
    })
}

/// Rewrites the attributes of each `<img>` of HTML that ammonia serialized with `rewrite`.
fn rewrite_images(html: &str, mut rewrite: impl FnMut(&mut Vec<(String, String)>)) -> String {
    let mut rewritten = String::with_capacity(html.len());
    for piece in pieces(html) {
        match piece {
            Piece::Tag(tag) if is_tag(tag, "img") => match image_attributes(tag) {
                Some(mut attributes) => {
                    rewrite(&mut attributes);
                    rewritten.push_str("<img");
                    for (name, value) in attributes {
                        rewritten.push_str(&format!(" {name}=\"{}\"", escape(&value)));
                    }
                    rewritten.push('>');
                }
                None => rewritten.push_str(tag),
            },
            Piece::Tag(text) | Piece::Text(text) => rewritten.push_str(text),
        }
    }
    rewritten
}

/// The attributes of an `<img>` tag that ammonia serialized, unescaped.
fn image_attributes(tag: &str) -> Option<Vec<(String, String)>> {
    let mut rest = tag.strip_prefix("<img")?.strip_suffix('>')?;
    let mut attributes = Vec::new();
    while let Some(attribute) = rest.strip_prefix(' ') {
        let (name, value) = attribute.split_once("=\"")?;
        let (value, after) = value.split_once('"')?;
        attributes.push((name.to_owned(), unescape(value)));
        rest = after;
    }
    rest.is_empty().then_some(attributes)
}

fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\u{a0}', "&nbsp;")
}

/// The document that the allow-list keeps of `value`: its nodes, marks and attributes that the
/// editor writes, with links and images whose URLs are safe, and no node deeper than
/// [`MAX_DEPTH`]. A value that isn't a document is an empty one.
fn sanitize_document(value: &Value) -> Value {
    match value.get("type") {
        Some(Value::String(kind)) if kind == "doc" => sanitize_node(value, 0),
        _ => None,
    }
    .unwrap_or_else(|| json!({ "type": "doc", "content": [] }))
}

fn sanitize_node(node: &Value, depth: usize) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    let kind = node.get("type")?.as_str()?;
    let attr = |name: &str| node.get("attrs").and_then(|attrs| attrs.get(name));
    let mut attrs = Map::new();
    let mut clean = Map::new();
    match kind {
        "paragraph" | "heading" => {
            if let Some(Value::String(align)) = attr("textAlign")
                && ALIGNMENTS.contains(&align.as_str())
            {
                attrs.insert("textAlign".to_owned(), Value::String(align.clone()));
            }
            if kind == "heading"
                && let Some(level) = attr("level")
                    .and_then(Value::as_u64)
                    .filter(|level| (1..=3).contains(level))
            {
                attrs.insert("level".to_owned(), level.into());
            }
        }
        "orderedList" => {
            if let Some(start) = attr("start").and_then(Value::as_u64) {
                attrs.insert("start".to_owned(), start.into());
            }
        }
        "text" => {
            let text = node.get("text")?.as_str().filter(|text| !text.is_empty())?;
            clean.insert("text".to_owned(), Value::String(text.to_owned()));
            let marks: Vec<Value> = node
                .get("marks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(sanitize_mark)
                .collect();
            if !marks.is_empty() {
                clean.insert("marks".to_owned(), Value::Array(marks));
            }
        }
        "image" => {
            for name in ["alt", "title", "id"] {
                if let Some(Value::String(text)) = attr(name) {
                    attrs.insert(name.to_owned(), Value::String(text.clone()));
                }
            }
            if let Some(Value::String(src)) = attr("src")
                && is_safe_url(src)
            {
                attrs.insert("src".to_owned(), Value::String(src.clone()));
            }
        }
        "hardBreak" => {}
        kind if BLOCKS.contains(&kind) => {}
        _ => return None,
    }
    let mut node_clean = Map::from_iter([("type".to_owned(), Value::String(kind.to_owned()))]);
    if !attrs.is_empty() {
        node_clean.insert("attrs".to_owned(), Value::Object(attrs));
    }
    if let Some(content) = node.get("content").and_then(Value::as_array) {
        let content: Vec<Value> = content
            .iter()
            .filter_map(|child| sanitize_node(child, depth + 1))
            .collect();
        if !content.is_empty() || kind == "doc" {
            node_clean.insert("content".to_owned(), Value::Array(content));
        }
    } else if kind == "doc" {
        node_clean.insert("content".to_owned(), Value::Array(Vec::new()));
    }
    node_clean.extend(clean);
    Some(Value::Object(node_clean))
}

fn sanitize_mark(mark: &Value) -> Option<Value> {
    let kind = mark.get("type")?.as_str()?;
    if MARKS.contains(&kind) {
        return Some(json!({ "type": kind }));
    }
    if kind != "link" {
        return None;
    }
    let attrs = mark.get("attrs")?;
    let href = attrs.get("href")?.as_str().filter(|href| is_safe_url(href))?;
    let mut clean = Map::from_iter([("href".to_owned(), Value::String(href.to_owned()))]);
    if attrs.get("target").and_then(Value::as_str) == Some("_blank") {
        clean.insert("target".to_owned(), Value::String("_blank".to_owned()));
    }
    Some(json!({ "type": "link", "attrs": clean }))
}

/// Whether `url` is relative or has one of [`URL_SCHEMES`], as a browser parses it.
fn is_safe_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(url) => URL_SCHEMES.contains(&url.scheme()),
        Err(error) => error == ParseError::RelativeUrlWithoutBase,
    }
}

/// Whether a document shows nothing: no text but spaces, no image and no rule.
fn is_blank_node(node: &Value) -> bool {
    match node.get("type").and_then(Value::as_str) {
        Some("text") => node["text"].as_str().is_none_or(|text| text.trim().is_empty()),
        Some("image" | "horizontalRule") => false,
        _ => node
            .get("content")
            .and_then(Value::as_array)
            .is_none_or(|content| content.iter().all(is_blank_node)),
    }
}

/// Calls `visit` with the attributes of each image node of a document, down to [`MAX_DEPTH`].
fn visit_images(node: &Value, depth: usize, visit: &mut impl FnMut(&Map<String, Value>)) {
    if depth > MAX_DEPTH {
        return;
    }
    if node.get("type").and_then(Value::as_str) == Some("image")
        && let Some(Value::Object(attrs)) = node.get("attrs")
    {
        visit(attrs);
    }
    for child in node.get("content").and_then(Value::as_array).into_iter().flatten() {
        visit_images(child, depth + 1, visit);
    }
}

fn visit_images_mut(node: &mut Value, depth: usize, visit: &mut impl FnMut(&mut Map<String, Value>)) {
    if depth > MAX_DEPTH {
        return;
    }
    if node.get("type").and_then(Value::as_str) == Some("image")
        && let Some(Value::Object(attrs)) = node.get_mut("attrs")
    {
        visit(attrs);
    }
    if let Some(Value::Array(content)) = node.get_mut("content") {
        for child in content {
            visit_images_mut(child, depth + 1, visit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(field: RichEditor<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&field)).unwrap()
    }

    fn html(value: &str) -> Value {
        sanitize(ContentFormat::Html, true, Value::String(value.to_owned()))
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
                .disable_toolbar_buttons(&[RichEditorTool::Undo])
                .file_attachments_accepted_file_types(["image/png"])
                .file_attachments_max_size_kb(512),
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
        let upload = editor.field.upload().expect("an editor uploads its attachments");
        assert_eq!(upload.content, Some(ContentFormat::Html));
        assert!(upload.storage.is_public());
        assert_eq!(upload.directory, "attachments");
        assert!(!editor.field.is_nullable());
    }

    #[test]
    fn html_keeps_only_what_the_editor_writes() {
        assert_eq!(
            html(r#"<p>Hi<script>alert(1)</script></p><img src="x.png" onerror="alert(1)"><style>p{}</style>"#),
            json!(r#"<p>Hi</p><img src="x.png">"#)
        );
        assert_eq!(
            html(r#"<h2 style="text-align: center; color: red" onclick="x()">Title</h2>"#),
            json!(r#"<h2 style="text-align:center">Title</h2>"#)
        );
        assert_eq!(
            html(
                r#"<p><a href="javascript:alert(1)" target="_top">a</a> <a href="https://halogen.rs" target="_blank">b</a></p>"#
            ),
            json!(
                r#"<p><a rel="noopener noreferrer nofollow">a</a> <a href="https://halogen.rs" target="_blank" rel="noopener noreferrer nofollow">b</a></p>"#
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
            sanitize(ContentFormat::Html, false, json!("<p></p>")),
            json!(""),
            "a text column that doesn't take null"
        );
        assert_eq!(sanitize(ContentFormat::Html, true, Value::Null), Value::Null);
        assert_eq!(
            sanitize(ContentFormat::Html, true, json!(7)),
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
        let content = sanitize(ContentFormat::Html, true, content);
        assert_eq!(
            attachment_ids(ContentFormat::Html, &content),
            ["token", "stored.png", "forged"]
        );
        let mut attached = content.clone();
        attach(ContentFormat::Html, &mut attached, |id| match id {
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
            attachment_ids(ContentFormat::Html, &attached),
            ["attachments/new.png", "stored.png"]
        );
    }

    #[test]
    fn json_keeps_only_what_the_editor_writes() {
        let document = json!({
            "type": "doc",
            "content": [
                { "type": "heading", "attrs": { "level": 2, "textAlign": "center", "onclick": "x()" }, "content": [
                    { "type": "text", "text": "Title", "marks": [{ "type": "bold" }, { "type": "highlight" }] },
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
            sanitize(ContentFormat::Json, true, document),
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
        assert_eq!(sanitize(ContentFormat::Json, false, empty), Value::Null);
        assert_eq!(sanitize(ContentFormat::Json, true, json!("<p>x</p>")), Value::Null);
        let mut deep = json!({ "type": "text", "text": "deep" });
        for _ in 0..MAX_DEPTH {
            deep = json!({ "type": "blockquote", "content": [deep] });
        }
        let document = json!({ "type": "doc", "content": [deep] });
        assert_eq!(
            sanitize(ContentFormat::Json, true, document),
            Value::Null,
            "the text is too deep"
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
            attachment_ids(ContentFormat::Json, &document),
            ["token", "stored.png", "forged"]
        );
        attach(ContentFormat::Json, &mut document, |id| match id {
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

    #[test]
    fn safe_urls_are_relative_or_web_mail_and_phone() {
        for url in [
            "https://halogen.rs",
            "http://x.test",
            "/posts",
            "posts/1",
            "#top",
            "mailto:a@b.c",
            "tel:+1",
        ] {
            assert!(is_safe_url(url), "{url}");
        }
        for url in [
            "javascript:alert(1)",
            " javascript:x",
            "java\tscript:x",
            "data:text/html,x",
            "vbscript:x",
        ] {
            assert!(!is_safe_url(url), "{url}");
        }
    }
}
