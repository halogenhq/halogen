use std::any::TypeId;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, LazyLock, Mutex, PoisonError, RwLock};

use ammonia::Builder;
use ammonia::url::{ParseError, Url};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::file_upload::{FileRules, FileStorage, FileVisibility, Upload};
use crate::branding::css_length;
use crate::form::{Field, field};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, RichContent};
use crate::rich_content::{Block, BlockType, CustomBlock, MentionSearch, Mentions, markdown};
use crate::schema::{self, Icon, RichEditorTool};
use crate::url::SCHEMES;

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

/// The alignments of a paragraph or a heading, as the editor's `text-align` styles them.
const ALIGNMENTS: [&str; 4] = ["start", "center", "end", "justify"];

/// The most columns a grid takes.
const MAX_GRID_COLUMNS: u64 = 12;

/// The elements the editor writes, which is all that its HTML keeps.
const TAGS: [&str; 37] = [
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
    "table",
    "colgroup",
    "col",
    "thead",
    "tbody",
    "tr",
    "th",
    "td",
];

/// The CSS properties that the editor's elements keep in their `style`: a block's alignment, a text
/// color, and a table's column widths.
const STYLES: [&str; 4] = ["text-align", "color", "width", "min-width"];

/// The values of a `<div>`'s `data-type`: a collapsible section's content, a grid and its columns.
const DIV_TYPES: [&str; 3] = ["detailsContent", "grid", "gridColumn"];

/// The attributes of a custom block's `<div>`, and of a mention's or a merge tag's `<span>`.
const NODE_ATTRIBUTES: [&str; 3] = ["data-id", "data-config", "data-label"];

/// The nodes and marks of TipTap's JSON document that the editor writes without attributes, beside
/// those whose attributes the sanitizer checks.
const BLOCKS: [&str; 12] = [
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

/// How a rich editor's column holds its content, or for a Markdown editor's attachments, Markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContentFormat {
    Html,
    Json,
    Markdown,
}

/// A plugin of rich editors: TipTap extensions, which the renderer loads from the registry under the
/// plugin's `NAME`, and the HTML elements and JSON nodes and marks that they write, with the
/// attributes of each, which the sanitizer of an editor with the plugin keeps. A host's asset module
/// registers the extensions with `registerHalogenEditorExtensions(NAME, load)` of
/// `@halogenhq/core/registry`, whose module imports `@tiptap/core` as the panel's import map shares it.
///
/// ```ignore
/// struct Callouts;
///
/// impl RichEditorPlugin for Callouts {
///     const NAME: &'static str = "callouts";
///     const ELEMENTS: &'static [(&'static str, &'static [&'static str])] = &[("aside", &["data-tone"])];
///     const NODES: &'static [(&'static str, &'static [&'static str])] = &[("callout", &["tone"])];
/// }
///
/// RichEditor::new(Post::content).plugin::<Callouts>()
/// ```
pub trait RichEditorPlugin: 'static {
    /// The name that the plugin's extensions are registered under.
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

/// Elements, nodes or marks by name, each with the attributes it keeps.
type Allowed = &'static [(&'static str, &'static [&'static str])];

/// What an editor's sanitizer, or a renderer's, keeps beside the editor's own output: the keys of its
/// text colors, its links' other schemes, its plugins' elements, nodes and marks, its custom blocks,
/// whether it takes mentions, and the names of its merge tags.
#[derive(Default)]
pub(crate) struct Rules {
    pub(crate) colors: Vec<String>,
    pub(crate) schemes: Vec<String>,
    pub(crate) elements: Vec<Allowed>,
    pub(crate) nodes: Vec<Allowed>,
    pub(crate) marks: Vec<Allowed>,
    pub(crate) blocks: Vec<Arc<dyn BlockType>>,
    pub(crate) mentions: bool,
    /// What the mentions search, for an editor's.
    pub(crate) mention_search: Option<Arc<MentionSearch>>,
    pub(crate) merge_tags: Vec<String>,
    /// Whether every merge tag is kept, as a renderer keeps them for its values to replace.
    pub(crate) every_merge_tag: bool,
    /// Whether the users who may edit a record write the field together, as an editor's
    /// [`collaborative`](RichEditor::collaborative) makes it.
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
    /// The declared custom block whose ID is `id`.
    pub(crate) fn block(&self, id: &str) -> Option<&Arc<dyn BlockType>> {
        self.blocks.iter().find(|block| block.id() == id)
    }

    /// Declares the custom block `B`, once.
    pub(crate) fn add_block<B: CustomBlock>(&mut self) {
        if self.block(B::ID).is_none() {
            self.blocks.push(Arc::new(Block::<B>::new()));
        }
    }

    /// Keeps the plugin `P`'s elements, nodes and marks.
    pub(crate) fn add_plugin<P: RichEditorPlugin>(&mut self) {
        self.elements.push(P::ELEMENTS);
        self.nodes.push(P::NODES);
        self.marks.push(P::MARKS);
    }

    /// Lets links take the URL schemes `protocols` beside the panel's.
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

    fn plugin_attributes(allowed: &[Allowed], name: &str) -> Option<&'static [&'static str]> {
        allowed
            .iter()
            .flat_map(|allowed| allowed.iter())
            .find_map(|(allowed, attributes)| (*allowed == name).then_some(*attributes))
    }

    /// Whether a plugin's element `name` takes the attribute `attribute`.
    fn element_takes(elements: &[Allowed], name: &str, attribute: &str) -> bool {
        elements
            .iter()
            .flat_map(|allowed| allowed.iter())
            .any(|(element, attributes)| *element == name && attributes.contains(&attribute))
    }
}

/// The rich content that a rich editor's file upload holds its attachments in: its format, and the
/// editor's sanitizer rules, which the builder settles before the panel boots.
#[derive(Debug, Clone)]
pub(crate) struct Content {
    format: ContentFormat,
    rules: Arc<RwLock<Rules>>,
}

impl Content {
    /// The attachments of a Markdown editor, whose images are Markdown's.
    pub(crate) fn markdown() -> Self {
        Self {
            format: ContentFormat::Markdown,
            rules: Arc::default(),
        }
    }

    pub(crate) fn is_markdown(&self) -> bool {
        self.format == ContentFormat::Markdown
    }

    /// The paths and tokens of the attachments that `value` holds. Markdown holds a stored image by
    /// its URL, which starts with `base`, the URL of the disk's root.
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

    /// The custom block of the editor whose ID is `id`.
    pub(crate) fn block(&self, id: &str) -> Option<Arc<dyn BlockType>> {
        self.rules().block(id).cloned()
    }

    /// What the editor's mentions search, when it takes mentions.
    pub(crate) fn mention_search(&self) -> Option<Arc<MentionSearch>> {
        self.rules().mention_search.clone()
    }

    /// Whether the editor is [`collaborative`](RichEditor::collaborative).
    pub(crate) fn is_collaborative(&self) -> bool {
        self.rules().collaborative
    }

    fn rules(&self) -> std::sync::RwLockReadGuard<'_, Rules> {
        self.rules.read().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A node that a floating toolbar shows beside, by the node the cursor is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// TipTap's name of the node.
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

    /// The CSS color of the text in either mode, as the editor styles it.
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
/// `Json<Value>` column, which it writes TipTap's JSON document into.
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
/// [`TextColor::defaults`] unless [`text_colors`](Self::text_colors) sets others, and a plugin adds
/// TipTap extensions with the elements that the sanitizer then keeps (see [`RichEditorPlugin`]).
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
    field: Field,
    format: ContentFormat,
    toolbar_buttons: Vec<Vec<ToolbarItem>>,
    floating_toolbars: BTreeMap<String, Vec<RichEditorTool>>,
    text_colors: Option<Vec<TextColor>>,
    sticky_toolbar: bool,
    min_height: Option<Cow<'static, str>>,
    max_height: Option<Cow<'static, str>>,
    resizable_images: bool,
    plugins: Vec<&'static str>,
    merge_tags: Vec<(String, String)>,
    rules: Arc<RwLock<Rules>>,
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
        let rules = Arc::new(RwLock::new(Rules::default()));
        let mut field = Field::of(&column, V::NULLABLE);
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
            plugins: Vec::new(),
            merge_tags: Vec::new(),
            rules,
            model: PhantomData,
        };
        editor.settle_colors();
        editor
    }

    /// Sets the toolbar's buttons and dropdowns, in groups, as in
    /// `toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::Link]])`.
    /// A dropdown is a [`ToolbarButtonGroup`], which goes among the tools as a [`ToolbarItem`]:
    /// `toolbar_buttons::<ToolbarItem>(&[&[Bold.into(), ToolbarButtonGroup::new("Heading", [H2, H3]).into()]])`.
    pub fn toolbar_buttons<T: Into<ToolbarItem> + Clone>(mut self, groups: &[&[T]]) -> Self {
        self.toolbar_buttons = groups
            .iter()
            .map(|group| group.iter().cloned().map(Into::into).collect())
            .collect();
        self.settle_colors();
        self
    }

    /// Takes `tools` off the toolbar and out of its dropdowns.
    pub fn disable_toolbar_buttons(mut self, tools: &[RichEditorTool]) -> Self {
        for group in &mut self.toolbar_buttons {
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
        self.toolbar_buttons.retain(|group| !group.is_empty());
        self.settle_colors();
        self
    }

    /// Shows `tools` beside the cursor while it is in a node of each kind, as in
    /// `floating_toolbars([(RichEditorNode::Table, &[RichEditorTool::TableAddRowAfter][..])])`. Where
    /// nodes nest, as a table in a grid, the cursor's innermost node's toolbar shows.
    pub fn floating_toolbars<'a>(
        mut self,
        toolbars: impl IntoIterator<Item = (RichEditorNode, &'a [RichEditorTool])>,
    ) -> Self {
        self.floating_toolbars = toolbars
            .into_iter()
            .map(|(node, tools)| (node.name().to_owned(), tools.to_vec()))
            .collect();
        self.settle_colors();
        self
    }

    /// Sets the colors that the text color tool offers, in order, in place of [`TextColor::defaults`].
    /// The content keeps only these colors' keys.
    pub fn text_colors(mut self, colors: impl IntoIterator<Item = TextColor>) -> Self {
        self.text_colors = Some(colors.into_iter().collect());
        self.settle_colors();
        self
    }

    /// Lets the toolbar scroll away with the content, rather than stay at the top of the view while
    /// the editor is in it.
    pub fn without_sticky_toolbar(mut self) -> Self {
        self.sticky_toolbar = false;
        self
    }

    /// Sets the editor's least height, a CSS length such as `"16rem"`, which is `10rem` unless set.
    #[track_caller]
    pub fn min_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.min_height = Some(css_length(height.into()));
        self
    }

    /// Sets the editor's greatest height, a CSS length such as `"40rem"`, past which its content
    /// scrolls.
    #[track_caller]
    pub fn max_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.max_height = Some(css_length(height.into()));
        self
    }

    /// Lets the user resize an image by its handles, which stores its width and height.
    pub fn resizable_images(mut self) -> Self {
        self.resizable_images = true;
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
        self.rules_mut().set_link_protocols(protocols);
        self
    }

    /// Adds the plugin `P`'s TipTap extensions, whose elements, nodes and marks the content keeps.
    pub fn plugin<P: RichEditorPlugin>(mut self) -> Self {
        if !self.plugins.contains(&P::NAME) {
            self.plugins.push(P::NAME);
            self.rules_mut().add_plugin::<P>();
        }
        self
    }

    /// Lets the user insert the custom block `B` from the custom blocks tool, which the toolbar
    /// needs: [`RichEditorTool::CustomBlocks`]. The content keeps a block of a type that the editor
    /// declares, with a config that decodes into it, and drops any other.
    pub fn custom_block<B: CustomBlock>(mut self) -> Self {
        self.rules_mut().add_block::<B>();
        self
    }

    /// Lets the user mention a record of `R` by typing `@`, from the records that `mentions`
    /// searches on the server: those of `R`'s resource in the panel, in its query scope, when its
    /// policy allows the user to `view_any` them. The content stores a mention as the record's key
    /// and its label at the time.
    pub fn mentions<R: 'static>(mut self, mentions: Mentions<R>) -> Self {
        let mut rules = self.rules_mut();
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
    /// label, as `merge_tags(SubscriberTag::options())` gives them. The content stores a tag by its
    /// name, and keeps only these; the renderer replaces each with its value (see
    /// [`RichContentRenderer::merge_tags`](crate::rich_content::RichContentRenderer::merge_tags)).
    ///
    /// # Panics
    ///
    /// When a tag doesn't serialize as a string.
    #[track_caller]
    pub fn merge_tags<T: Serialize, L: Into<String>>(mut self, tags: impl IntoIterator<Item = (T, L)>) -> Self {
        self.merge_tags = tags
            .into_iter()
            .map(|(tag, label)| (merge_tag_name(&tag), label.into()))
            .collect();
        let names = self.merge_tags.iter().map(|(name, _)| name.clone()).collect();
        self.rules_mut().merge_tags = names;
        self
    }

    /// Lets the users who may edit a record write the field together, as one shared Yjs document per
    /// record and field, each seeing the others' carets and selections. A user joins the document
    /// only when the resource's policy lets them `update` the record, and the field is theirs to
    /// write on the edit page as it opens on the record's saved values: not hidden from them by
    /// `visible_to`, read-only for them, disabled there, or hidden or disabled by a condition such as
    /// `disabled_when`. A user whom the server refuses edits the field alone, as a plain editor.
    ///
    /// Syncing never publishes: the document is a draft, kept in the table of the panel's
    /// [`collaboration_drafts`](crate::Panel::collaboration_drafts), and it is the field's value in
    /// each open form. The record changes only when someone saves, through the resource's update, its
    /// validation and its version check, and a document with no draft starts from the field's saved
    /// value. An image attached in the document uploads for the record, so that any participant's save
    /// takes it, and once a save stores it, the draft holds its path and its URL in place of its
    /// token, which every open editor receives. The panel must broadcast through Reverb, which carries
    /// the edits between the browsers; without it, the field is a plain editor.
    pub fn collaborative(mut self) -> Self {
        self.rules_mut().collaborative = true;
        self
    }

    fn rules_mut(&mut self) -> std::sync::RwLockWriteGuard<'_, Rules> {
        self.rules.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether a toolbar of the editor holds `tool`.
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

    /// The colors that the text color tool offers: none without the tool.
    fn colors(&self) -> Vec<TextColor> {
        match self.has_tool(RichEditorTool::TextColor) {
            true => self.text_colors.clone().unwrap_or_else(TextColor::defaults),
            false => Vec::new(),
        }
    }

    fn settle_colors(&mut self) {
        let colors = self.colors().iter().map(|color| color.name.to_owned()).collect();
        self.rules_mut().colors = colors;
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
            plugins: self.plugins.iter().map(|name| (*name).to_owned()).collect(),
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
            merge_tags: self
                .merge_tags
                .iter()
                .map(|(name, label)| schema::MergeTag {
                    name: name.clone(),
                    label: label.clone(),
                })
                .collect(),
            collaborative: self.rules.read().unwrap_or_else(PoisonError::into_inner).collaborative,
        }
    }
}

field!(RichEditor<V>);

/// The name that the content stores a merge tag by: its serde form, which must be a string.
#[track_caller]
pub(crate) fn merge_tag_name<T: Serialize>(tag: &T) -> String {
    match serde_json::to_value(tag) {
        Ok(Value::String(name)) if !name.is_empty() => name,
        _ => panic!("a merge tag must serialize as a name, such as a unit variant of an enum"),
    }
}

/// The content a save writes for `value`: sanitized, or for an empty editor, `null`, or an empty
/// string for a text column that doesn't take `null`. A JSON value that isn't a document is reset to
/// an empty one, as Filament resets it, and a non-text HTML value is left for the write to reject.
fn sanitize(format: ContentFormat, rules: &Rules, nullable: bool, value: Value) -> Value {
    match (format, value) {
        (_, Value::Null) => Value::Null,
        (ContentFormat::Html, Value::String(html)) => {
            let html = settle_nodes(&html_builder(rules).clean(&html).to_string(), rules);
            match is_blank_html(&html) {
                true if nullable => Value::Null,
                true => Value::String(String::new()),
                false => Value::String(html),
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
fn attachment_ids(format: ContentFormat, rules: &Rules, value: &Value) -> Vec<String> {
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
fn attach(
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

static DEFAULT_RULES: LazyLock<Rules> = LazyLock::new(Rules::default);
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
        match settle_node(name, &mut attributes, rules) {
            true => settled.push_str(&opening_tag(name, &attributes)),
            false => dropped = 1,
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
            Some(match attrs.is_empty() {
                true => json!({ "type": kind }),
                false => json!({ "type": kind, "attrs": attrs }),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;
    use crate::rich_content::tests::Quote;

    fn schema<V: 'static>(field: RichEditor<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&field)).unwrap()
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
        let content = editor.field.upload().and_then(Upload::content).cloned().unwrap();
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
        assert_eq!(
            upload.content.as_ref().map(|content| content.format),
            Some(ContentFormat::Html)
        );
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
            html(r#"<h2 style="text-align: center; position: fixed" onclick="x()">Title</h2>"#),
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

    impl RichEditorPlugin for Callouts {
        const NAME: &'static str = "callouts";
        const ELEMENTS: Allowed = &[("aside", &["data-tone"])];
        const NODES: Allowed = &[("callout", &["tone"])];
        const MARKS: Allowed = &[("keyword", &[])];
    }

    /// The rules of `editor`, as its save sanitizes with them.
    fn rules_of<V>(editor: &RichEditor<Post, V>) -> std::sync::RwLockReadGuard<'_, Rules> {
        editor.rules.read().unwrap()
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
                .disable_toolbar_buttons(&[H4])
                .floating_toolbars([(RichEditorNode::Table, &[TableAddRowAfter, TableDelete][..])])
                .min_height("12rem")
                .max_height("40rem")
                .resizable_images()
                .without_sticky_toolbar()
                .link_protocols(["ftp"])
                .plugin::<Callouts>(),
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
            (&content["linkProtocols"], &content["plugins"]),
            (&json!(["ftp"]), &json!(["callouts"]))
        );

        let plain = schema(RichEditor::new(Post::BODY));
        for absent in ["textColors", "floatingToolbars", "withoutStickyToolbar", "plugins"] {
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
    fn html_keeps_the_editors_own_colors_protocols_and_plugins() {
        use RichEditorTool::*;
        let editor = RichEditor::new(Post::BODY)
            .toolbar_buttons(&[&[TextColor]])
            .text_colors([super::TextColor::new("brand", "Brand", "#0369a1").dark("#7dd3fc")])
            .link_protocols(["ftp"])
            .plugin::<Callouts>();
        let content = json!(concat!(
            r#"<p><span data-color="brand" style="color: light-dark(#0369a1, #7dd3fc); position: fixed">a</span>"#,
            r#"<span data-color="red">b</span><a href="ftp://files.test/a">c</a></p>"#,
            r#"<aside data-tone="info" data-x="1" onclick="x()"><p>d</p></aside>"#,
        ));
        assert_eq!(
            sanitize(ContentFormat::Html, &rules_of(&editor), true, content.clone()),
            json!(concat!(
                r#"<p><span data-color="brand" style="color:light-dark(#0369a1, #7dd3fc)">a</span>"#,
                r#"<span>b</span><a href="ftp://files.test/a" rel="noopener noreferrer nofollow">c</a></p>"#,
                r#"<aside data-tone="info"><p>d</p></aside>"#,
            ))
        );
        assert_eq!(
            html(content.as_str().unwrap()),
            json!(concat!(
                r#"<p><span style="color:light-dark(#0369a1, #7dd3fc)">a</span><span>b</span>"#,
                r#"<a rel="noopener noreferrer nofollow">c</a></p><p>d</p>"#,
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
            .plugin::<Callouts>();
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
}
