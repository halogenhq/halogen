mod sanitize;
#[cfg(test)]
mod tests;

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, PoisonError, RwLock};

use ammonia::url::{ParseError, Url};
use laravel::validation::{self, Message, Rule, RuleError, ValidationRule};
use serde::Serialize;
use serde_json::{Value, json};

pub(crate) use self::sanitize::{
    DEFAULT_RULES, Piece, escape, is_tag, node_type, opening_tag, pieces, rewrite_images, sanitize_html,
    sanitize_html_with, tag_attributes, text_of, unescape,
};
use self::sanitize::{attach, attachment_ids, detach, sanitize, text_length};
use super::file_upload::{FileRules, FileStorage, FileVisibility, Upload};
use crate::form::{DefaultWith, Field, RuleKind, field, json_schema, word};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, RichContent};
use crate::panel::css_length;
use crate::rich_content::{Block, BlockType, CustomBlock, MentionSearch, Mentions, markdown};
use crate::schema::{self, Icon, RichEditorTool};
use crate::url::SCHEMES;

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

const ACCEPTED_FILE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];
const MAX_SIZE_KB: u32 = 12_288;

// As Filament's limit.
const MAX_DEPTH: usize = 100;

const ALIGNMENTS: [&str; 4] = ["start", "center", "end", "justify"];

const MAX_GRID_COLUMNS: u64 = 12;

const TAGS: [&str; 39] = [
    "p",
    "br",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "strong",
    "em",
    "u",
    "s",
    "sub",
    "sup",
    "code",
    "mark",
    "small",
    "span",
    "pre",
    "blockquote",
    "ul",
    "ol",
    "li",
    "a",
    "img",
    "hr",
    "div",
    "details",
    "summary",
    "figure",
    "figcaption",
    "table",
    "colgroup",
    "col",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
];

const STYLES: [&str; 4] = ["text-align", "color", "width", "min-width"];

const DIV_TYPES: [&str; 3] = ["detailsContent", "grid", "gridColumn"];

const NODE_ATTRIBUTES: [&str; 3] = ["data-id", "data-config", "data-label"];

const BLOCKS: [&str; 14] = [
    "doc",
    "blockquote",
    "bulletList",
    "listItem",
    "codeBlock",
    "horizontalRule",
    "lead",
    "details",
    "detailsSummary",
    "detailsContent",
    "tableRow",
    "gridColumn",
    "figure",
    "figcaption",
];
const MARKS: [&str; 9] = [
    "bold",
    "italic",
    "underline",
    "strike",
    "code",
    "subscript",
    "superscript",
    "highlight",
    "small",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContentFormat {
    Html,
    Json,
    Markdown,
}

/// An extension of rich editors: TipTap extensions, which the renderer loads from the registry under
/// `NAME`, and the HTML elements and JSON nodes and marks that they write, with the attributes of
/// each, which the sanitizer of an editor with the extension keeps. A host's asset module registers
/// the TipTap extensions with `registerHalogenEditorExtensions(NAME, load)` of
/// `@halogenhq/core/registry`, whose module imports `@tiptap/core` as the panel's import map shares it.
///
/// ```ignore
/// struct Callouts;
///
/// impl RichEditorExtension for Callouts {
///     const NAME: &'static str = "callouts";
///     const ELEMENTS: &'static [(&'static str, &'static [&'static str])] = &[("aside", &["data-tone"])];
///     const NODES: &'static [(&'static str, &'static [&'static str])] = &[("callout", &["tone"])];
/// }
///
/// RichEditor::new(Post::content).extension::<Callouts>()
/// ```
pub trait RichEditorExtension: 'static {
    /// The name that the TipTap extensions are registered under.
    const NAME: &'static str;
    /// The HTML elements that the extensions write, each with the attributes it keeps. A URL
    /// attribute, such as `href`, keeps only the URLs that the editor's links take.
    const ELEMENTS: &'static [(&'static str, &'static [&'static str])] = &[];
    /// The JSON nodes that the extensions write, each with the attributes it keeps, whose values are
    /// strings, numbers or booleans.
    const NODES: &'static [(&'static str, &'static [&'static str])] = &[];
    /// The JSON marks that the extensions write, each with the attributes it keeps.
    const MARKS: &'static [(&'static str, &'static [&'static str])] = &[];
}

type Allowed = &'static [(&'static str, &'static [&'static str])];

#[derive(Default)]
pub(crate) struct Rules {
    pub(crate) colors: Vec<String>,
    pub(crate) schemes: Vec<String>,
    pub(crate) elements: Vec<Allowed>,
    pub(crate) nodes: Vec<Allowed>,
    pub(crate) marks: Vec<Allowed>,
    pub(crate) blocks: Vec<Arc<dyn BlockType>>,
    pub(crate) mentions: bool,
    pub(crate) mention_search: Option<Arc<MentionSearch>>,
    pub(crate) merge_tags: Vec<String>,
    pub(crate) every_merge_tag: bool,
    pub(crate) collaborative: bool,
}

impl fmt::Debug for Rules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rules")
            .field("colors", &self.colors)
            .field("schemes", &self.schemes)
            .field(
                "blocks",
                &self.blocks.iter().map(|block| block.id()).collect::<Vec<_>>(),
            )
            .field("mentions", &self.mentions)
            .field("merge_tags", &self.merge_tags)
            .field("collaborative", &self.collaborative)
            .finish_non_exhaustive()
    }
}

impl Rules {
    pub(crate) fn block(&self, id: &str) -> Option<&Arc<dyn BlockType>> {
        self.blocks.iter().find(|block| block.id() == id)
    }

    pub(crate) fn add_block<B: CustomBlock>(&mut self) {
        if self.block(B::ID).is_none() {
            self.blocks.push(Arc::new(Block::<B>::new()));
        }
    }

    pub(crate) fn add_extension<E: RichEditorExtension>(&mut self) {
        self.elements.push(E::ELEMENTS);
        self.nodes.push(E::NODES);
        self.marks.push(E::MARKS);
    }

    #[track_caller]
    pub(crate) fn set_link_protocols(&mut self, protocols: impl IntoIterator<Item = &'static str>) {
        self.schemes = protocols
            .into_iter()
            .map(|scheme| {
                let valid = scheme.starts_with(|first: char| first.is_ascii_lowercase())
                    && scheme
                        .chars()
                        .all(|char| char.is_ascii_lowercase() || char.is_ascii_digit() || "+-.".contains(char));
                assert!(
                    valid && !["javascript", "vbscript", "data", "blob", "file"].contains(&scheme),
                    "`{scheme}` isn't a link protocol that a rich editor takes"
                );
                scheme.to_owned()
            })
            .collect();
    }

    fn is_merge_tag(&self, name: &str) -> bool {
        self.every_merge_tag || self.merge_tags.iter().any(|tag| tag == name)
    }

    fn has_merge_tags(&self) -> bool {
        self.every_merge_tag || !self.merge_tags.is_empty()
    }

    fn is_link(&self, url: &str) -> bool {
        match Url::parse(url) {
            Ok(url) => SCHEMES.contains(&url.scheme()) || self.schemes.iter().any(|scheme| scheme == url.scheme()),
            Err(error) => error == ParseError::RelativeUrlWithoutBase,
        }
    }

    fn extension_attributes(allowed: &[Allowed], name: &str) -> Option<&'static [&'static str]> {
        allowed
            .iter()
            .flat_map(|allowed| allowed.iter())
            .find_map(|(allowed, attributes)| (*allowed == name).then_some(*attributes))
    }

    fn element_takes(elements: &[Allowed], name: &str, attribute: &str) -> bool {
        elements
            .iter()
            .flat_map(|allowed| allowed.iter())
            .any(|(element, attributes)| *element == name && attributes.contains(&attribute))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Content {
    format: ContentFormat,
    rules: Arc<RwLock<Rules>>,
}

impl Content {
    pub(crate) fn markdown() -> Self {
        Self {
            format: ContentFormat::Markdown,
            rules: Arc::default(),
        }
    }

    pub(crate) fn is_markdown(&self) -> bool {
        self.format == ContentFormat::Markdown
    }

    pub(crate) fn attachment_ids(&self, value: &Value, base: Option<&str>) -> Vec<String> {
        match (self.format, value) {
            (ContentFormat::Markdown, Value::String(text)) => markdown::attachment_ids(text, base.unwrap_or_default()),
            (ContentFormat::Markdown, _) => Vec::new(),
            (format, value) => attachment_ids(format, &self.rules(), value),
        }
    }

    pub(crate) fn attach(
        &self,
        value: &mut Value,
        base: Option<&str>,
        resolve: impl Fn(&str) -> Option<(String, Option<String>)>,
    ) {
        match (self.format, value) {
            (ContentFormat::Markdown, Value::String(text)) => {
                markdown::attach(text, base.unwrap_or_default(), resolve);
            }
            (ContentFormat::Markdown, _) => {}
            (format, value) => attach(format, &self.rules(), value, resolve),
        }
    }

    // Without its attached images.
    pub(crate) fn detach(&self, value: &mut Value, base: Option<&str>) {
        match (self.format, value) {
            (ContentFormat::Markdown, Value::String(text)) => markdown::detach(text, base.unwrap_or_default()),
            (ContentFormat::Markdown, _) => {}
            (format, value) => detach(format, &self.rules(), value),
        }
    }

    // Of what a save keeps, or none when that is blank.
    fn length(&self, value: Value) -> Option<usize> {
        match sanitize(self.format, &self.rules(), true, value) {
            Value::Null => None,
            kept => Some(text_length(&kept)),
        }
    }

    pub(crate) fn block(&self, id: &str) -> Option<Arc<dyn BlockType>> {
        self.rules().block(id).cloned()
    }

    pub(crate) fn mention_search(&self) -> Option<Arc<MentionSearch>> {
        self.rules().mention_search.clone()
    }

    pub(crate) fn is_collaborative(&self) -> bool {
        self.rules().collaborative
    }

    fn rules(&self) -> std::sync::RwLockReadGuard<'_, Rules> {
        self.rules.read().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Clone)]
enum TextLength {
    Min(usize, Content),
    Max(usize, Content),
}

impl ValidationRule for TextLength {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let (Self::Min(_, content) | Self::Max(_, content)) = self;
        let sent = field.value.and_then(|value| value.deserialize::<Value>().ok());
        let Some(length) = sent.and_then(|value| content.length(value)) else {
            return Ok(());
        };
        let (key, name, limit) = match self {
            Self::Min(min, _) if length < *min => ("validation.min.string", "min", min),
            Self::Max(max, _) if length > *max => ("validation.max.string", "max", max),
            _ => return Ok(()),
        };
        Err(field.reject(Message::new(word(key).await).with(name, limit.to_string())))
    }
}

/// A node that a floating toolbar shows beside, by the node the cursor is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RichEditorNode {
    /// A paragraph.
    Paragraph,
    /// A heading of any level.
    Heading,
    /// A lead paragraph.
    Lead,
    /// A quotation.
    Blockquote,
    /// A block of code.
    CodeBlock,
    /// A bulleted list.
    BulletList,
    /// A numbered list.
    OrderedList,
    /// An image.
    Image,
    /// A collapsible section.
    Details,
    /// A table.
    Table,
    /// A grid.
    Grid,
}

impl RichEditorNode {
    fn name(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Heading => "heading",
            Self::Lead => "lead",
            Self::Blockquote => "blockquote",
            Self::CodeBlock => "codeBlock",
            Self::BulletList => "bulletList",
            Self::OrderedList => "orderedList",
            Self::Image => "image",
            Self::Details => "details",
            Self::Table => "table",
            Self::Grid => "grid",
        }
    }
}

/// A dropdown of a rich editor's toolbar, as Filament's: its trigger shows the icon of its tool that
/// is on where the cursor is, or else its first tool's, unless [`icon`](Self::icon) fixes one.
///
/// ```ignore
/// ToolbarButtonGroup::new("Heading", [RichEditorTool::H2, RichEditorTool::H3]).textual_buttons()
/// ```
#[derive(Debug, Clone)]
pub struct ToolbarButtonGroup {
    label: Label,
    tools: Vec<RichEditorTool>,
    icon: Option<Icon>,
    textual_buttons: bool,
}

impl ToolbarButtonGroup {
    /// A dropdown named `label`, which holds `tools`.
    pub fn new(label: impl Into<Label>, tools: impl IntoIterator<Item = RichEditorTool>) -> Self {
        Self {
            label: label.into(),
            tools: tools.into_iter().collect(),
            icon: None,
            textual_buttons: false,
        }
    }

    /// Shows `icon` on the trigger, whatever tool is on.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Lists the tools by their labels beside their icons.
    pub fn textual_buttons(mut self) -> Self {
        self.textual_buttons = true;
        self
    }
}

/// A button of a rich editor's toolbar, or a dropdown of buttons, which
/// [`toolbar_buttons`](RichEditor::toolbar_buttons) takes.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ToolbarItem {
    /// A button.
    Tool(RichEditorTool),
    /// A dropdown.
    Group(ToolbarButtonGroup),
}

impl From<RichEditorTool> for ToolbarItem {
    fn from(tool: RichEditorTool) -> Self {
        Self::Tool(tool)
    }
}

impl From<ToolbarButtonGroup> for ToolbarItem {
    fn from(group: ToolbarButtonGroup) -> Self {
        Self::Group(group)
    }
}

impl ToolbarItem {
    fn tools(&self) -> &[RichEditorTool] {
        match self {
            Self::Tool(tool) => std::slice::from_ref(tool),
            Self::Group(group) => &group.tools,
        }
    }

    fn to_schema(&self) -> schema::RichEditorToolbarItem {
        match self {
            Self::Tool(tool) => schema::RichEditorToolbarItem::Tool(*tool),
            Self::Group(group) => schema::RichEditorToolbarItem::Group(schema::ToolbarButtonGroup {
                label: group.label.text(),
                tools: group.tools.clone(),
                icon: group.icon,
                textual_buttons: group.textual_buttons,
            }),
        }
    }
}

/// A color of a rich editor's text color tool: the key that the content stores in `data-color`, the
/// tool's label, and the CSS color of the text, in light mode and, unless [`dark`](Self::dark) sets
/// another, in dark mode.
///
/// ```ignore
/// TextColor::new("brand", "Brand", "#0369a1").dark("#7dd3fc")
/// ```
#[derive(Debug, Clone)]
pub struct TextColor {
    name: &'static str,
    label: Option<Label>,
    color: &'static str,
    dark_color: &'static str,
}

impl TextColor {
    /// A color stored as `name`, such as `"brand"`.
    ///
    /// # Panics
    ///
    /// When `name` holds anything but ASCII letters, digits, `-` and `_`, or `color` isn't a CSS color.
    #[track_caller]
    pub fn new(name: &'static str, label: impl Into<Label>, color: &'static str) -> Self {
        Self::named(name, Some(label.into()), color)
    }

    #[track_caller]
    fn named(name: &'static str, label: Option<Label>, color: &'static str) -> Self {
        assert!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte)),
            "the text color `{name}` needs a name of ASCII letters, digits, `-` and `_`"
        );
        Self {
            name,
            label,
            color: css_color(color),
            dark_color: color,
        }
    }

    /// The color of the text in dark mode.
    #[track_caller]
    pub fn dark(mut self, color: &'static str) -> Self {
        self.dark_color = css_color(color);
        self
    }

    /// The colors that an editor's text color tool offers unless
    /// [`text_colors`](RichEditor::text_colors) sets others: Tailwind's red, orange, amber, green,
    /// teal, blue, violet and pink, at their 600 shades in light mode and 400 in dark mode, as
    /// Filament's, which the panel names in the user's language.
    pub fn defaults() -> Vec<Self> {
        [
            ("red", "#dc2626", "#f87171"),
            ("orange", "#ea580c", "#fb923c"),
            ("amber", "#d97706", "#fbbf24"),
            ("green", "#16a34a", "#4ade80"),
            ("teal", "#0d9488", "#2dd4bf"),
            ("blue", "#2563eb", "#60a5fa"),
            ("violet", "#7c3aed", "#a78bfa"),
            ("pink", "#db2777", "#f472b6"),
        ]
        .into_iter()
        .map(|(name, color, dark)| Self::named(name, None, color).dark(dark))
        .collect()
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn css(&self) -> String {
        format!("light-dark({}, {})", self.color, self.dark_color)
    }

    fn to_schema(&self) -> schema::TextColor {
        schema::TextColor {
            name: self.name.to_owned(),
            label: self.label.as_ref().map(Label::text),
            color: self.color.to_owned(),
            dark_color: self.dark_color.to_owned(),
        }
    }
}

#[track_caller]
fn css_color(color: &'static str) -> &'static str {
    assert!(
        !color.trim().is_empty() && !color.contains([';', '{', '}', '<', '>', '"', '\'']),
        "`{color}` isn't a CSS color: give one such as `#0369a1` or `oklch(0.5 0.1 240)`"
    );
    color
}

/// A rich text editor, built on TipTap, for a text column, which it writes HTML into, or a
/// `serde_json::Value` column, which it writes TipTap's JSON document into.
///
/// The server sanitizes the content of every save against an allow-list of the elements, attributes
/// and URL schemes that the editor writes, so the stored content is safe whatever the browser sends:
/// a `<script>`, an `onerror` attribute or a `javascript:` link is dropped. An empty editor writes
/// `null`, or an empty string to a text column that doesn't take `null`.
///
/// Images attach as a [`FileUpload`](crate::form::FileUpload)'s files upload, and take its tamper
/// protection, which is always on: each image's `data-id` must be a token that this session uploaded
/// for the field, or for a [`collaborative`](Self::collaborative) editor, that any participant of its
/// document uploaded for the record, or the path of an image that the record being edited already
/// holds, or the save is a `422`. The save stores each upload on the attachments' disk, and once it commits, deletes the
/// images that the content no longer holds. An image on a public disk keeps its URL in the content;
/// a private one is shown through a signed URL that the edit page makes.
///
/// The toolbar stays at the top of the view while the editor is in it, and the tools that don't fit
/// its width move into an overflow menu at its end. The text color tool offers
/// [`TextColor::defaults`] unless [`text_colors`](Self::text_colors) sets others, and an extension adds
/// TipTap extensions with the elements that the sanitizer then keeps (see [`RichEditorExtension`]).
///
/// A [custom block](Self::custom_block) is a typed block with a form, which the content stores with
/// its config, and which the server previews in the editor and renders with
/// [`rich_content::render`](crate::rich_content::render). [`mentions`](Self::mentions) lets the user
/// mention records as they type `@`, from a search on the server, and
/// [`merge_tags`](Self::merge_tags) inserts typed placeholders that the renderer fills. The
/// sanitizer keeps only the blocks, mentions and merge tags that the editor declares.
///
/// ```ignore
/// RichEditor::new(Post::body).file_attachments_disk("public").file_attachments_directory("attachments")
/// RichEditor::new(Post::content).toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic]])
/// ```
pub struct RichEditor<M, V> {
    spec: RichEditorSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct RichEditorSpec {
    field: Field,
    format: ContentFormat,
    toolbar_buttons: Vec<Vec<ToolbarItem>>,
    floating_toolbars: BTreeMap<String, Vec<RichEditorTool>>,
    text_colors: Option<Vec<TextColor>>,
    sticky_toolbar: bool,
    min_height: Option<Cow<'static, str>>,
    max_height: Option<Cow<'static, str>>,
    resizable_images: bool,
    extensions: Vec<&'static str>,
    merge_tags: Vec<(String, Label)>,
    rules: Arc<RwLock<Rules>>,
}

impl<M, V> std::fmt::Debug for RichEditor<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RichEditor")
            .field("sticky_toolbar", &self.spec.sticky_toolbar)
            .field("resizable_images", &self.spec.resizable_images)
            .finish_non_exhaustive()
    }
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
        let rules = Arc::new(RwLock::new(Rules::default()));
        let mut field = Field::of(&column, V::NULLABLE);
        if !V::JSON {
            field.rules_mut().text();
        }
        field.set_json_schema(if V::JSON {
            || json_schema::schema(json!({ "type": "object" }))
        } else {
            || json_schema::schema(json!({ "type": "string", "contentMediaType": "text/html" }))
        });
        field.set_upload(Upload {
            storage: FileStorage::default(),
            directory: String::new(),
            rules: FileRules {
                image: true,
                accepted_file_types: ACCEPTED_FILE_TYPES.map(String::from).into(),
                max_size: Some(MAX_SIZE_KB),
                ..FileRules::default()
            },
            content: Some(Content {
                format,
                rules: Arc::clone(&rules),
            }),
            ..Upload::default()
        });
        let nullable = V::NULLABLE;
        let sanitizer = Arc::clone(&rules);
        field.add_dehydrate(move |value| {
            sanitize(
                format,
                &sanitizer.read().unwrap_or_else(PoisonError::into_inner),
                nullable,
                value,
            )
        });
        let mut editor = Self {
            spec: RichEditorSpec {
                field,
                format,
                toolbar_buttons: DEFAULT_TOOLBAR
                    .iter()
                    .map(|group| group.iter().copied().map(ToolbarItem::Tool).collect())
                    .collect(),
                floating_toolbars: BTreeMap::new(),
                text_colors: None,
                sticky_toolbar: true,
                min_height: None,
                max_height: None,
                resizable_images: false,
                extensions: Vec::new(),
                merge_tags: Vec::new(),
                rules,
            },
            model: PhantomData,
        };
        editor.spec.settle_colors();
        editor
    }

    /// Sets the content that the create page starts with for the user who opens it, which `default`
    /// gives: HTML, or TipTap's JSON document for a JSON column, as in
    /// `default_with(async |_: &User| Ok("<p>Dear reader,</p>"))`. A create also
    /// writes it when the input leaves the field out.
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, S>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = S> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<Value>,
        V: RichContent,
    {
        self.spec.field.set_default_with(default, |content| {
            let content = content.into();
            let holds = if V::JSON {
                content.is_object()
            } else {
                content.is_string()
            };
            holds.then_some(content)
        });
        self
    }

    /// Sets the toolbar's buttons and dropdowns, in groups, as in
    /// `toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])`.
    /// A dropdown is a [`ToolbarButtonGroup`], which goes among the tools as a [`ToolbarItem`]:
    /// `toolbar_buttons::<ToolbarItem>(&[&[Bold.into(), ToolbarButtonGroup::new("Heading", [H2, H3]).into()]])`.
    pub fn toolbar_buttons<T: Into<ToolbarItem> + Clone>(mut self, groups: &[&[T]]) -> Self {
        self.spec.toolbar_buttons = groups
            .iter()
            .map(|group| group.iter().cloned().map(Into::into).collect())
            .collect();
        self.spec.settle_colors();
        self
    }

    /// Takes `tools` off the toolbar and out of its dropdowns.
    pub fn without_toolbar_buttons(mut self, tools: &[RichEditorTool]) -> Self {
        for group in &mut self.spec.toolbar_buttons {
            for item in group.iter_mut() {
                if let ToolbarItem::Group(dropdown) = item {
                    dropdown.tools.retain(|tool| !tools.contains(tool));
                }
            }
            group.retain(|item| match item {
                ToolbarItem::Tool(tool) => !tools.contains(tool),
                ToolbarItem::Group(dropdown) => !dropdown.tools.is_empty(),
            });
        }
        self.spec.toolbar_buttons.retain(|group| !group.is_empty());
        self.spec.settle_colors();
        self
    }

    /// Shows `tools` beside the cursor while it is in a node of each kind, as in
    /// `floating_toolbars([(RichEditorNode::Table, &[RichEditorTool::TableAddRowAfter][..])])`. Where
    /// nodes nest, as a table in a grid, the cursor's innermost node's toolbar shows.
    pub fn floating_toolbars<'a>(
        mut self,
        toolbars: impl IntoIterator<Item = (RichEditorNode, &'a [RichEditorTool])>,
    ) -> Self {
        self.spec.floating_toolbars = toolbars
            .into_iter()
            .map(|(node, tools)| (node.name().to_owned(), tools.to_vec()))
            .collect();
        self.spec.settle_colors();
        self
    }

    /// Sets the colors that the text color tool offers, in order, in place of [`TextColor::defaults`].
    /// The content keeps only these colors' keys.
    pub fn text_colors(mut self, colors: impl IntoIterator<Item = TextColor>) -> Self {
        self.spec.text_colors = Some(colors.into_iter().collect());
        self.spec.settle_colors();
        self
    }

    /// Lets the toolbar scroll away with the content, rather than stay at the top of the view while
    /// the editor is in it.
    pub fn without_sticky_toolbar(mut self) -> Self {
        self.spec.sticky_toolbar = false;
        self
    }

    /// Sets the editor's least height, a CSS length such as `"16rem"`, which is `10rem` unless set.
    #[track_caller]
    pub fn min_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.spec.min_height = Some(css_length(height.into()));
        self
    }

    /// Sets the editor's greatest height, a CSS length such as `"40rem"`, past which its content
    /// scrolls.
    #[track_caller]
    pub fn max_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.spec.max_height = Some(css_length(height.into()));
        self
    }

    /// Allows at most `max` characters of text. The markup, the images and the line ends don't count. The editor takes
    /// a longer text and the save refuses it, so show the count with
    /// `below_content(Slot::character_count())`.
    pub fn max_length(mut self, max: usize) -> Self {
        let rule = Rule::custom(TextLength::Max(max, self.spec.content()));
        self.spec
            .field
            .rules_mut()
            .content_length(RuleKind::MaxLength, max, rule);
        self
    }

    /// Requires at least `min` characters of text, when the editor isn't empty.
    pub fn min_length(mut self, min: usize) -> Self {
        let rule = Rule::custom(TextLength::Min(min, self.spec.content()));
        self.spec
            .field
            .rules_mut()
            .content_length(RuleKind::MinLength, min, rule);
        self
    }

    /// Lets the user resize an image by its handles, which stores its width and height.
    pub fn resizable_images(mut self) -> Self {
        self.spec.resizable_images = true;
        self
    }

    /// Lets links take the URL schemes `protocols` beside `http`, `https`, `mailto` and `tel`, as in
    /// `link_protocols(["ftp"])`.
    ///
    /// # Panics
    ///
    /// On a scheme that isn't one, or that runs script or embeds content: `javascript`, `vbscript`,
    /// `data`, `blob` and `file`.
    #[track_caller]
    pub fn link_protocols(mut self, protocols: impl IntoIterator<Item = &'static str>) -> Self {
        self.spec.rules_mut().set_link_protocols(protocols);
        self
    }

    /// Adds the TipTap extensions of `E`, whose elements, nodes and marks the content keeps.
    pub fn extension<E: RichEditorExtension>(mut self) -> Self {
        if !self.spec.extensions.contains(&E::NAME) {
            self.spec.extensions.push(E::NAME);
            self.spec.rules_mut().add_extension::<E>();
        }
        self
    }

    /// Lets the user insert the custom block `B` from the custom blocks tool, which the toolbar
    /// needs: [`RichEditorTool::CustomBlocks`]. The content keeps a block of a type that the editor
    /// declares, with a config that decodes into it, and drops any other.
    pub fn custom_block<B: CustomBlock>(mut self) -> Self {
        self.spec.rules_mut().add_block::<B>();
        self
    }

    /// Lets the user mention a record of `R` by typing `@`, from the records that `mentions`
    /// searches on the server: those of `R`'s resource in the panel, in its query scope, when its
    /// policy allows the user to `view_any` them. The content stores a mention as the record's key
    /// and its label at the time.
    pub fn mentions<R: 'static>(mut self, mentions: Mentions<R>) -> Self {
        let mut rules = self.spec.rules_mut();
        rules.mentions = true;
        rules.mention_search = Some(Arc::new(MentionSearch {
            model: TypeId::of::<R>(),
            options: mentions.into_options(),
        }));
        drop(rules);
        self
    }

    /// Lets the user insert `tags` by typing `{{` or from the merge tags tool
    /// ([`RichEditorTool::MergeTags`]), each a value of a type whose serde form is its name, with its
    /// label, as
    /// `merge_tags(SubscriberTag::options())` gives them. The content stores a tag by its name, and
    /// keeps only these; the renderer replaces each with its value (see
    /// [`RichContentRenderer::merge_tags_with`](crate::rich_content::RichContentRenderer::merge_tags_with)).
    ///
    /// # Panics
    ///
    /// When a tag doesn't serialize as a string.
    #[track_caller]
    pub fn merge_tags<T: Serialize, L: Into<Label>>(mut self, tags: impl IntoIterator<Item = (T, L)>) -> Self {
        self.spec.merge_tags = tags
            .into_iter()
            .map(|(tag, label)| (merge_tag_name(&tag), label.into()))
            .collect();
        let names = self.spec.merge_tags.iter().map(|(name, _)| name.clone()).collect();
        self.spec.rules_mut().merge_tags = names;
        self
    }

    /// Lets the users who may edit a record write the field together, as one shared Yjs document per
    /// record and field, each seeing the others' carets and selections. A user joins the document
    /// only when the resource's policy lets them `update` the record, and the field is theirs to
    /// write on the edit page as it opens on the record's saved values: not hidden from them by
    /// `visible_for`, read-only for them, disabled there, or hidden or disabled by an expression such as
    /// `disabled_when`. A user whom the server refuses edits the field alone, as a plain editor.
    ///
    /// Syncing never publishes: the document is a draft, kept in the table of the panel's
    /// [`collaboration_drafts`](crate::Panel::collaboration_drafts), and it is the field's value in
    /// each open form. The record changes only when someone saves, through the resource's update, its
    /// validation and its version check, and a document with no draft starts from the field's saved
    /// value. An image attached in the document uploads for the record, so that any participant's save
    /// takes it, and once a save stores it, the draft holds its path and its URL in place of its
    /// token, which every open editor receives. The panel fails to boot without
    /// [`broadcasting`](crate::Panel::broadcasting), which carries the edits between the browsers. Without
    /// a Reverb server, the field is a plain editor.
    pub fn collaborative(mut self) -> Self {
        self.spec.rules_mut().collaborative = true;
        self
    }

    /// Stores the attached images on the disk named `disk`, as `config/filesystems` configures it.
    /// The images of the disk named `public` have public URLs, which the content keeps, and any
    /// other disk's are shown through signed URLs that expire, unless
    /// [`file_attachments_visibility`](Self::file_attachments_visibility) says otherwise.
    pub fn file_attachments_disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.upload_mut().storage.set_disk(disk.into());
        self
    }

    /// Stores the attached images in `directory` of the disk, such as `"attachments"`.
    pub fn file_attachments_directory(mut self, directory: &str) -> Self {
        self.spec.upload_mut().directory = directory.trim_matches('/').to_owned();
        self
    }

    /// Whether the content keeps the images' public URLs, or the editor shows them through signed
    /// URLs that last 30 minutes.
    pub fn file_attachments_visibility(mut self, visibility: FileVisibility) -> Self {
        self.spec.upload_mut().storage.set_visibility(visibility);
        self
    }

    /// Takes only images of these MIME types, which the `mimes` rule checks by the file's content.
    pub fn file_attachments_accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.spec.upload_mut().rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes images of at most `kilobytes` kilobytes of 1,024 bytes. More than Laravel's
    /// upload limit of 16 MB raises that limit for the panel's uploads.
    pub fn file_attachments_max_size(mut self, kilobytes: u32) -> Self {
        self.spec.upload_mut().rules.max_size = Some(kilobytes);
        self
    }

    /// Keeps the attached images on their disk when their record is deleted for good, such as those of content that
    /// the application publishes elsewhere. Without it they go with the record, as
    /// [`FileUpload::without_deleting_files_with_record`](crate::form::FileUpload::without_deleting_files_with_record) tells.
    pub fn without_deleting_files_with_record(mut self) -> Self {
        self.spec.upload_mut().without_deleting_with_record = true;
        self
    }
}

impl RichEditorSpec {
    fn rules_mut(&mut self) -> std::sync::RwLockWriteGuard<'_, Rules> {
        self.rules.write().unwrap_or_else(PoisonError::into_inner)
    }

    fn content(&self) -> Content {
        Content {
            format: self.format,
            rules: Arc::clone(&self.rules),
        }
    }

    fn has_tool(&self, tool: RichEditorTool) -> bool {
        self.toolbar_buttons
            .iter()
            .flatten()
            .any(|item| item.tools().contains(&tool))
            || self
                .floating_toolbars
                .values()
                .flatten()
                .any(|floating| *floating == tool)
    }

    fn colors(&self) -> Vec<TextColor> {
        if self.has_tool(RichEditorTool::TextColor) {
            self.text_colors.clone().unwrap_or_else(TextColor::defaults)
        } else {
            Vec::new()
        }
    }

    fn settle_colors(&mut self) {
        let colors = self.colors().iter().map(|color| color.name.to_owned()).collect();
        self.rules_mut().colors = colors;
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
            max_length: self.field.field_rules().max_length_hint(),
            min_length: self.field.field_rules().min_length_hint(),
            toolbar_buttons: self
                .toolbar_buttons
                .iter()
                .map(|group| group.iter().map(ToolbarItem::to_schema).collect())
                .collect(),
            file_attachments_accepted_file_types: rules.accepted_file_types,
            file_attachments_max_size: rules.max_size,
            without_sticky_toolbar: !self.sticky_toolbar,
            floating_toolbars: self.floating_toolbars.clone(),
            min_height: self.min_height.as_deref().map(str::to_owned),
            max_height: self.max_height.as_deref().map(str::to_owned),
            resizable_images: self.resizable_images,
            link_protocols: self
                .rules
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .schemes
                .clone(),
            text_colors: self.colors().iter().map(TextColor::to_schema).collect(),
            extensions: self.extensions.iter().map(|name| (*name).to_owned()).collect(),
            custom_blocks: self
                .rules
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .blocks
                .iter()
                .map(|block| schema::RichEditorBlock {
                    id: block.id().to_owned(),
                    label: block.label(),
                    icon: block.icon(),
                })
                .collect(),
            mentions: self.rules.read().unwrap_or_else(PoisonError::into_inner).mentions,
            merge_tags: merge_tags_schema(&self.merge_tags),
            collaborative: self.rules.read().unwrap_or_else(PoisonError::into_inner).collaborative,
        }
    }
}

field!(RichEditor<V>, RichEditorSpec);

#[track_caller]
pub(crate) fn merge_tag_name<T: Serialize>(tag: &T) -> String {
    match serde_json::to_value(tag) {
        Ok(Value::String(name)) if !name.is_empty() => name,
        _ => panic!("a merge tag must serialize as a name, such as a unit variant of an enum"),
    }
}

pub(crate) fn merge_tags_schema(tags: &[(String, Label)]) -> Vec<schema::MergeTag> {
    tags.iter()
        .map(|(name, label)| schema::MergeTag {
            name: name.clone(),
            label: label.text(),
        })
        .collect()
}
