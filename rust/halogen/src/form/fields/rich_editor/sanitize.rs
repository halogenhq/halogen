//! What a rich editor's save keeps of its content: the HTML and the JSON documents sanitized to the
//! tags, nodes, marks and attributes that the editor's tools and plugins allow, and the attachments
//! they hold.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use ammonia::Builder;
use serde_json::{Map, Value, json};

use super::{
    ALIGNMENTS, BLOCKS, ContentFormat, DIV_TYPES, MARKS, MAX_DEPTH, MAX_GRID_COLUMNS, NODE_ATTRIBUTES, Rules, STYLES,
    TAGS,
};
use crate::url::SCHEMES;

/// The content a save writes for `value`: sanitized, or for an empty editor, `null`, or an empty
/// string for a text column that doesn't take `null`. A JSON value that isn't a document is reset to
/// an empty one, as Filament resets it, and a non-text HTML value is left for the write to reject.
pub(super) fn sanitize(format: ContentFormat, rules: &Rules, nullable: bool, value: Value) -> Value {
    match (format, value) {
        (_, Value::Null) => Value::Null,
        (ContentFormat::Html, Value::String(html)) => {
            let html = settle_nodes(&html_builder(rules).clean(&html).to_string(), rules);
            if !is_blank_html(&html) {
                Value::String(html)
            } else if nullable {
                Value::Null
            } else {
                Value::String(String::new())
            }
        }
        (ContentFormat::Html | ContentFormat::Markdown, value) => value,
        (ContentFormat::Json, value) => {
            let document = sanitize_document(&value, rules);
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
pub(super) fn attachment_ids(format: ContentFormat, rules: &Rules, value: &Value) -> Vec<String> {
    match (format, value) {
        (ContentFormat::Html, Value::String(html)) => {
            let ids = Arc::new(Mutex::new(Vec::new()));
            let found = Arc::clone(&ids);
            let mut builder = html_builder(rules);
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
        (ContentFormat::Html | ContentFormat::Markdown, _) => Vec::new(),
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
pub(super) fn attach(
    format: ContentFormat,
    rules: &Rules,
    value: &mut Value,
    resolve: impl Fn(&str) -> Option<(String, Option<String>)>,
) {
    match (format, value) {
        (ContentFormat::Html, Value::String(html)) => {
            let mut approved = HashSet::new();
            let rewritten = rewrite_images(&html_builder(rules).clean(html).to_string(), |attributes| {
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
            let mut builder = html_builder(rules);
            builder.attribute_filter(move |element, attribute, value| match (element, attribute) {
                ("img", "data-id") if !approved.contains(value) => None,
                _ => Some(value.into()),
            });
            *html = builder.clean(&rewritten).to_string();
        }
        (ContentFormat::Html | ContentFormat::Markdown, _) => {}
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

pub(super) static DEFAULT_RULES: LazyLock<Rules> = LazyLock::new(Rules::default);
static HTML: LazyLock<Builder<'static>> = LazyLock::new(|| html_builder(&DEFAULT_RULES));

/// `html` with only what the editor's allow-list keeps, as a field's Markdown hint and helper text and a
/// notification's Markdown body reach the browser.
pub(crate) fn sanitize_html(html: &str) -> String {
    settle_nodes(&HTML.clean(html).to_string(), &DEFAULT_RULES)
}

/// The allow-list of the editor's HTML: its elements, their attributes, the styles of `STYLES`, and
/// links and images whose URLs are relative or have one of the panel's schemes (`crate::url`) or the
/// editor's link protocols. A `<div>` keeps only the `lead` class and the `data-type`s of
/// `DIV_TYPES`, a grid at most 12 columns, and a `<span>` only the `data-color` of the editor's text
/// colors. A `<script>` or a `<style>` is dropped with its content, and links open without access to
/// the page. A plugin's elements keep the attributes it names. A `<div>` and a `<span>` keep the
/// `data-type`s of the custom blocks, mentions and merge tags only where the rules declare them, and
/// every `<div>` and `<span>` keeps their `data-id`, `data-config` and `data-label`, which
/// [`settle_nodes`] then checks.
pub(crate) fn html_builder(rules: &Rules) -> Builder<'_> {
    static GRID_COLUMNS: LazyLock<Vec<String>> =
        LazyLock::new(|| (1..=MAX_GRID_COLUMNS).map(|columns| columns.to_string()).collect());
    let styled = || HashSet::from(["style"]);
    let mut attributes = HashMap::from([
        ("a", HashSet::from(["href"])),
        (
            "img",
            HashSet::from(["src", "alt", "title", "data-id", "width", "height"]),
        ),
        ("ol", HashSet::from(["start"])),
        ("p", styled()),
        ("h1", styled()),
        ("h2", styled()),
        ("h3", styled()),
        ("h4", styled()),
        ("h5", styled()),
        ("h6", styled()),
        ("span", styled()),
        ("table", styled()),
        ("col", styled()),
        ("th", HashSet::from(["colspan", "rowspan", "colwidth"])),
        ("td", HashSet::from(["colspan", "rowspan", "colwidth"])),
    ]);
    let mut div_types = HashSet::from(DIV_TYPES);
    let mut span_types = HashSet::new();
    if !rules.blocks.is_empty() {
        div_types.insert("customBlock");
    }
    if rules.mentions {
        span_types.insert("mention");
    }
    if rules.has_merge_tags() {
        span_types.insert("mergeTag");
    }
    // Kept for `settle_nodes`, which tells a node that the editor doesn't declare by them.
    attributes.insert("div", HashSet::from(NODE_ATTRIBUTES));
    attributes.entry("span").or_default().extend(NODE_ATTRIBUTES);
    let mut tags = HashSet::from(TAGS);
    for (element, allowed) in rules.elements.iter().flat_map(|allowed| allowed.iter()) {
        tags.insert(element);
        attributes.entry(element).or_default().extend(allowed.iter().copied());
    }
    let mut schemes = HashSet::from(SCHEMES);
    schemes.extend(rules.schemes.iter().map(String::as_str));
    let mut builder = Builder::default();
    builder
        .tags(tags)
        .clean_content_tags(HashSet::from(["script", "style"]))
        .tag_attributes(attributes)
        .tag_attribute_values(HashMap::from([
            ("a", HashMap::from([("target", HashSet::from(["_blank"]))])),
            (
                "div",
                HashMap::from([
                    ("data-type", div_types),
                    ("data-cols", GRID_COLUMNS.iter().map(String::as_str).collect()),
                ]),
            ),
            (
                "span",
                HashMap::from([
                    ("data-color", rules.colors.iter().map(String::as_str).collect()),
                    ("data-type", span_types),
                    (
                        "data-mention-suggestion-char",
                        HashSet::from_iter(rules.mentions.then_some("@")),
                    ),
                ]),
            ),
        ]))
        .allowed_classes(HashMap::from([("div", HashSet::from(["lead"]))]))
        .generic_attributes(HashSet::new())
        .url_schemes(schemes)
        .link_rel(Some("noopener noreferrer nofollow"))
        .filter_style_properties(HashSet::from(STYLES));
    builder
}

/// A tag of HTML that ammonia serialized, from its `<` to its `>`, or the text between two tags.
///
/// Ammonia's serializer escapes `<` and `>` in text and in attribute values, so every `<` starts a
/// tag that the next `>` ends, and it quotes every attribute value with `"`, which it escapes.
pub(crate) enum Piece<'a> {
    Text(&'a str),
    Tag(&'a str),
}

pub(crate) fn pieces(mut html: &str) -> impl Iterator<Item = Piece<'_>> {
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
pub(crate) fn is_tag(tag: &str, name: &str) -> bool {
    tag.strip_prefix('<')
        .and_then(|tag| tag.strip_prefix(name))
        .is_some_and(|rest| rest.starts_with([' ', '>']))
}

/// Whether HTML that ammonia serialized shows nothing: no text but spaces, no image and no rule.
fn is_blank_html(html: &str) -> bool {
    pieces(html).all(|piece| match piece {
        Piece::Text(text) => text.replace("&nbsp;", " ").trim().is_empty(),
        Piece::Tag(tag) => !is_tag(tag, "img") && !is_tag(tag, "hr") && node_type(tag) != Some("customBlock"),
    })
}

/// Rewrites the attributes of each `<img>` of HTML that ammonia serialized with `rewrite`.
pub(crate) fn rewrite_images(html: &str, rewrite: impl FnMut(&mut Vec<(String, String)>)) -> String {
    rewrite_tags(html, &["img"], rewrite)
}

/// Rewrites the attributes of each opening tag of the elements `names` of HTML that ammonia
/// serialized with `rewrite`.
fn rewrite_tags(html: &str, names: &[&str], mut rewrite: impl FnMut(&mut Vec<(String, String)>)) -> String {
    let mut rewritten = String::with_capacity(html.len());
    for piece in pieces(html) {
        match piece {
            Piece::Tag(tag) if names.iter().any(|name| is_tag(tag, name)) => match tag_attributes(tag) {
                Some((name, mut attributes)) => {
                    rewrite(&mut attributes);
                    rewritten.push_str(&opening_tag(name, &attributes));
                }
                None => rewritten.push_str(tag),
            },
            Piece::Tag(text) | Piece::Text(text) => rewritten.push_str(text),
        }
    }
    rewritten
}

/// An opening tag of the element `name` with `attributes`, escaped as ammonia escapes them.
pub(crate) fn opening_tag(name: &str, attributes: &[(String, String)]) -> String {
    let mut tag = format!("<{name}");
    for (name, value) in attributes {
        tag.push_str(&format!(" {name}=\"{}\"", escape(value)));
    }
    tag.push('>');
    tag
}

/// The `data-type` of an opening tag that ammonia serialized.
pub(crate) fn node_type(tag: &str) -> Option<&str> {
    let (_, rest) = tag.split_once(" data-type=\"")?;
    rest.split_once('"').map(|(kind, _)| kind)
}

/// Checks the custom blocks, mentions and merge tags of HTML that ammonia serialized with `rules`.
/// A block stays when its type is declared and its config decodes into it, with the config as the
/// block writes it, and is dropped otherwise, with whatever it holds: a block holds nothing, and a
/// `<div>` with a config but no type is a block whose type ammonia didn't keep. A mention or a merge
/// tag that the editor doesn't declare becomes plain text, and no other element keeps a node's
/// attributes, unless a plugin's element takes them.
pub(crate) fn settle_nodes(html: &str, rules: &Rules) -> String {
    let mut settled = String::with_capacity(html.len());
    // How deep the reader is in a dropped block.
    let mut dropped = 0_usize;
    for piece in pieces(html) {
        let tag = match piece {
            Piece::Tag(tag) if dropped > 0 => {
                if tag.starts_with("</div") {
                    dropped -= 1;
                } else if is_tag(tag, "div") {
                    dropped += 1;
                }
                continue;
            }
            Piece::Text(_) if dropped > 0 => continue,
            Piece::Tag(tag) if is_tag(tag, "div") || is_tag(tag, "span") => tag,
            Piece::Tag(text) | Piece::Text(text) => {
                settled.push_str(text);
                continue;
            }
        };
        let Some((name, mut attributes)) = tag_attributes(tag) else {
            settled.push_str(tag);
            continue;
        };
        if settle_node(name, &mut attributes, rules) {
            settled.push_str(&opening_tag(name, &attributes));
        } else {
            dropped = 1;
        }
    }
    settled
}

/// Settles the node attributes of a `<div>` or `<span>`, and answers whether the element stays.
fn settle_node(name: &str, attributes: &mut Vec<(String, String)>, rules: &Rules) -> bool {
    let take = |attributes: &mut Vec<(String, String)>, key: &str| {
        let position = attributes.iter().position(|(attribute, _)| attribute == key)?;
        Some(attributes.remove(position).1)
    };
    let kind = take(attributes, "data-type");
    let [id, config, label] = NODE_ATTRIBUTES.map(|key| take(attributes, key));
    let node = match (name, kind.as_deref()) {
        ("div", Some("customBlock")) => {
            let settled = id.zip(config).and_then(|(id, config)| {
                let config = rules.block(&id)?.config(&serde_json::from_str(&config).ok()?)?;
                Some((id, config.to_string()))
            });
            let Some((id, config)) = settled else {
                return false;
            };
            vec![("data-id", id), ("data-config", config)]
        }
        ("div", None) if config.is_some() && !Rules::element_takes(&rules.elements, name, "data-config") => {
            return false;
        }
        ("span", Some("mention")) => match id.zip(label) {
            Some((id, label)) => vec![("data-id", id), ("data-label", label)],
            None => {
                take(attributes, "data-mention-suggestion-char");
                Vec::new()
            }
        },
        ("span", Some("mergeTag")) => match id.filter(|id| rules.is_merge_tag(id)) {
            Some(id) => vec![("data-id", id)],
            None => Vec::new(),
        },
        _ => NODE_ATTRIBUTES
            .into_iter()
            .zip([id, config, label])
            .filter(|(key, _)| Rules::element_takes(&rules.elements, name, key))
            .filter_map(|(key, value)| Some((key, value?)))
            .collect(),
    };
    let kind = kind.filter(|kind| !node.is_empty() || !matches!(kind.as_str(), "mention" | "mergeTag"));
    let node = kind
        .map(|kind| ("data-type", kind))
        .into_iter()
        .chain(node)
        .map(|(key, value)| (key.to_owned(), value));
    attributes.splice(0..0, node);
    true
}

/// The element and the attributes of an opening tag that ammonia serialized, unescaped.
pub(crate) fn tag_attributes(tag: &str) -> Option<(&str, Vec<(String, String)>)> {
    let tag = tag.strip_prefix('<')?.strip_suffix('>')?;
    let end = tag.find(' ').unwrap_or(tag.len());
    let (name, mut rest) = tag.split_at(end);
    let mut attributes = Vec::new();
    while let Some(attribute) = rest.strip_prefix(' ') {
        let (name, value) = attribute.split_once("=\"")?;
        let (value, after) = value.split_once('"')?;
        attributes.push((name.to_owned(), unescape(value)));
        rest = after;
    }
    rest.is_empty().then_some((name, attributes))
}

fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}

pub(crate) fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\u{a0}', "&nbsp;")
}

/// The document that the allow-list keeps of `value`: its nodes, marks and attributes that the
/// editor and its plugins write, with links and images whose URLs are safe, and no node deeper than
/// [`MAX_DEPTH`]. A value that isn't a document is an empty one.
fn sanitize_document(value: &Value, rules: &Rules) -> Value {
    match value.get("type") {
        Some(Value::String(kind)) if kind == "doc" => sanitize_node(value, 0, rules),
        _ => None,
    }
    .unwrap_or_else(|| json!({ "type": "doc", "content": [] }))
}

fn sanitize_node(node: &Value, depth: usize, rules: &Rules) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    let kind = node.get("type")?.as_str()?;
    let attr = |name: &str| node.get("attrs").and_then(|attrs| attrs.get(name));
    let count = |name: &str, most: u64| {
        attr(name)
            .and_then(Value::as_u64)
            .filter(|count| (1..=most).contains(count))
    };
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
                && let Some(level) = count("level", 6)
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
                .filter_map(|mark| sanitize_mark(mark, rules))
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
            for name in ["width", "height"] {
                if let Some(size) = attr(name).and_then(Value::as_u64) {
                    attrs.insert(name.to_owned(), size.into());
                }
            }
            if let Some(Value::String(src)) = attr("src")
                && DEFAULT_RULES.is_link(src)
            {
                attrs.insert("src".to_owned(), Value::String(src.clone()));
            }
        }
        "table" => {}
        "tableCell" | "tableHeader" => {
            for name in ["colspan", "rowspan"] {
                if let Some(span) = count(name, u64::from(u16::MAX)) {
                    attrs.insert(name.to_owned(), span.into());
                }
            }
            if let Some(Value::Array(widths)) = attr("colwidth")
                && widths.iter().all(Value::is_u64)
            {
                attrs.insert("colwidth".to_owned(), Value::Array(widths.clone()));
            }
        }
        "grid" => {
            if let Some(columns) = count("cols", MAX_GRID_COLUMNS) {
                attrs.insert("cols".to_owned(), columns.into());
            }
        }
        "hardBreak" => {}
        "customBlock" => {
            let id = attr("id")?.as_str()?;
            let config = rules.block(id)?.config(attr("config")?)?;
            attrs.insert("id".to_owned(), Value::String(id.to_owned()));
            attrs.insert("config".to_owned(), config);
        }
        "mention" if rules.mentions => {
            let id = match attr("id")? {
                Value::String(id) => id.clone(),
                Value::Number(id) => id.to_string(),
                _ => return None,
            };
            attrs.insert("id".to_owned(), Value::String(id));
            if let Some(Value::String(label)) = attr("label") {
                attrs.insert("label".to_owned(), Value::String(label.clone()));
            }
            if attr("mentionSuggestionChar").and_then(Value::as_str) == Some("@") {
                attrs.insert("mentionSuggestionChar".to_owned(), Value::String("@".to_owned()));
            }
        }
        "mergeTag" => {
            let id = attr("id")?.as_str().filter(|id| rules.is_merge_tag(id))?;
            attrs.insert("id".to_owned(), Value::String(id.to_owned()));
        }
        kind if BLOCKS.contains(&kind) => {}
        kind => {
            let allowed = Rules::plugin_attributes(&rules.nodes, kind)?;
            attrs = plugin_attrs(node.get("attrs"), allowed);
        }
    }
    let mut node_clean = Map::from_iter([("type".to_owned(), Value::String(kind.to_owned()))]);
    if !attrs.is_empty() {
        node_clean.insert("attrs".to_owned(), Value::Object(attrs));
    }
    if let Some(content) = node.get("content").and_then(Value::as_array) {
        let content: Vec<Value> = content
            .iter()
            .filter_map(|child| sanitize_node(child, depth + 1, rules))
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

fn sanitize_mark(mark: &Value, rules: &Rules) -> Option<Value> {
    let kind = mark.get("type")?.as_str()?;
    if MARKS.contains(&kind) {
        return Some(json!({ "type": kind }));
    }
    let attrs = mark.get("attrs");
    match kind {
        "link" => {
            let attrs = attrs?;
            let href = attrs.get("href")?.as_str().filter(|href| rules.is_link(href))?;
            let mut clean = Map::from_iter([("href".to_owned(), Value::String(href.to_owned()))]);
            if attrs.get("target").and_then(Value::as_str) == Some("_blank") {
                clean.insert("target".to_owned(), Value::String("_blank".to_owned()));
            }
            Some(json!({ "type": "link", "attrs": clean }))
        }
        "textColor" => {
            let color = attrs?.get("data-color")?.as_str()?;
            rules
                .colors
                .iter()
                .any(|known| known == color)
                .then(|| json!({ "type": "textColor", "attrs": { "data-color": color } }))
        }
        kind => {
            let allowed = Rules::plugin_attributes(&rules.marks, kind)?;
            let attrs = plugin_attrs(attrs, allowed);
            Some(if attrs.is_empty() {
                json!({ "type": kind })
            } else {
                json!({ "type": kind, "attrs": attrs })
            })
        }
    }
}

/// The attributes of a plugin's node or mark that it names, whose values are strings, numbers or
/// booleans.
fn plugin_attrs(attrs: Option<&Value>, allowed: &[&str]) -> Map<String, Value> {
    allowed
        .iter()
        .filter_map(|name| {
            let value = attrs?.get(*name)?;
            matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_))
                .then(|| ((*name).to_owned(), value.clone()))
        })
        .collect()
}

/// Whether a document shows nothing: no text but spaces, no image and no rule.
fn is_blank_node(node: &Value) -> bool {
    match node.get("type").and_then(Value::as_str) {
        Some("text") => node["text"].as_str().is_none_or(|text| text.trim().is_empty()),
        Some("image" | "horizontalRule" | "customBlock" | "mention" | "mergeTag") => false,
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
