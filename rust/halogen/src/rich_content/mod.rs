//! Rich content beyond the editor's own nodes, and its rendering: the custom blocks that a
//! [`RichEditor`](crate::form::RichEditor) inserts, its mentions and merge tags, and
//! [`render`], which turns stored content into the HTML that a page shows. [`fill_merge_tags`] fills
//! the tags of plain text.
//!
//! ```ignore
//! #[derive(halogen::Input, Serialize, Deserialize)]
//! pub struct MeetupCard {
//!     pub meetup_id: i64,
//! }
//!
//! impl CustomBlock for MeetupCard {
//!     const ID: &'static str = "meetup-card";
//!
//!     fn label() -> Label {
//!         "Meetup card".into()
//!     }
//!
//!     async fn form(form: Form<Self>) -> laravel::Result<Form<Self>> {
//!         Ok(form.components([Select::new(MeetupCard::meetup_id).options(upcoming().await?).required()]))
//!     }
//!
//!     async fn render(&self) -> laravel::Result<Html> {
//!         view("blocks.meetup-card", context! { meetup => Meetup::find(self.meetup_id).await? }).render()
//!     }
//! }
//!
//! RichEditor::new(Post::content).custom_block::<MeetupCard>().mentions(Mentions::new(User::name))
//! ```

mod html;
mod http;
pub(crate) mod markdown;
mod merge_tags;

use std::any::TypeId;
use std::collections::HashMap;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use laravel::validation::Rule;
use laravel::view::Html;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

pub(crate) use self::http::{block_form, block_preview, mentions, stored_block_preview};
pub(crate) use self::merge_tags::KnownMergeTags;
use self::merge_tags::tag_of;
pub use self::merge_tags::{MergeTagValue, fill_merge_tags};
use crate::action::Input;
use crate::form::fields::rich_editor::{
    Piece, Rules, escape, is_tag, node_type, pieces, rewrite_images, sanitize_html_with, tag_attributes,
};
use crate::form::{FileStorage, FileVisibility, Form, FormSpec, RichEditorExtension, TextColor};
use crate::i18n::Label;
use crate::model_column::{HasQuery, ModelColumn, Searchable};
use crate::resource::{BoxFuture, RecordOptions};
use crate::schema::{self, Icon, Operation};

/// A block that a rich editor inserts with a form, as Filament's custom blocks: a typed input whose
/// values the content stores as the block's config, which the editor previews and [`render`]
/// renders through the block's own HTML. Declare it on an editor with
/// [`custom_block`](crate::form::RichEditor::custom_block) and on a renderer with
/// [`RichContentRenderer::custom_block`].
///
/// The block is a [`halogen::Input`](crate::Input): its form's fields take its keys as their
/// columns, and a config that doesn't decode into it is dropped from the content. The form takes a
/// form's own fields, without a file upload, a relationship or `unique`, and is built for each
/// request, so its options can come from the database.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a custom block of a rich editor",
    label = "no `impl halogen::rich_content::CustomBlock` for this type",
    note = "implement `halogen::rich_content::CustomBlock` for `{Self}` with its `ID`, `label` and form"
)]
pub trait CustomBlock: Input + Sync {
    /// What the content stores as the block's type, unique among an editor's blocks.
    const ID: &'static str;

    /// What the custom blocks tool and the block's modal call it, as `"Meetup card".into()`.
    fn label() -> Label;

    /// The icon beside its label in the custom blocks tool.
    fn icon() -> Option<Icon> {
        None
    }

    /// The form that the user fills as they insert or edit the block.
    fn form(form: Form<Self>) -> impl Future<Output = laravel::Result<Form<Self>>> + Send;

    /// The block's HTML, which the application trusts: escape what it holds, as a view does.
    fn render(&self) -> impl Future<Output = laravel::Result<Html>> + Send;

    /// What the editor shows of the block: its [`render`](Self::render) unless it says otherwise.
    fn preview(&self) -> impl Future<Output = laravel::Result<Html>> + Send {
        self.render()
    }
}

pub(crate) trait BlockType: Send + Sync {
    fn id(&self) -> &'static str;

    fn label(&self) -> String;

    fn icon(&self) -> Option<Icon>;

    fn config(&self, config: &Value) -> Option<Value>;

    fn form(&self) -> BoxFuture<'_, schema::Form>;

    fn preview(&self, values: Map<String, Value>) -> BoxFuture<'_, schema::RichEditorBlockPreview>;

    // Without the form's rules, which check a block as the user inserts it.
    fn stored_preview<'a>(&'a self, config: &'a Value) -> BoxFuture<'a, schema::RichEditorBlockPreview>;

    fn render<'a>(&'a self, config: &'a Value) -> BoxFuture<'a, Html>;
}

pub(crate) struct Block<B>(PhantomData<fn() -> B>);

impl<B> Block<B> {
    pub(crate) fn new() -> Self {
        Self(PhantomData)
    }
}

impl<B: CustomBlock> Block<B> {
    async fn form() -> laravel::Result<FormSpec> {
        let form = FormSpec::from(B::form(Form::new()).await?);
        if let Err(error) = form.check(&[]) {
            return Err(laravel::Error::msg(format!(
                "the form of the custom block `{}`: {error}",
                B::ID
            )));
        }
        let unsupported = form.fields().find(|field| {
            field.is_unique()
                || field.upload().is_some()
                || field.related_models().next().is_some()
                || field.has_policy()
        });
        match unsupported {
            Some(field) => Err(laravel::Error::msg(format!(
                "the `{}` field of the custom block `{}` can't be unique, upload files, choose a relationship or \
                 have a policy: a block's form takes a form's own fields",
                field.name(),
                B::ID
            ))),
            None => Ok(form),
        }
    }
}

impl<B: CustomBlock> BlockType for Block<B> {
    fn id(&self) -> &'static str {
        B::ID
    }

    fn label(&self) -> String {
        B::label().text()
    }

    fn icon(&self) -> Option<Icon> {
        B::icon()
    }

    fn config(&self, config: &Value) -> Option<Value> {
        let block = serde_json::from_value::<B>(config.clone()).ok()?;
        serde_json::to_value(block).ok().filter(Value::is_object)
    }

    fn form(&self) -> BoxFuture<'_, schema::Form> {
        Box::pin(async {
            let form = Self::form().await?;
            Ok(form.to_schema_for(&form.guest_access().await?))
        })
    }

    fn preview(&self, values: Map<String, Value>) -> BoxFuture<'_, schema::RichEditorBlockPreview> {
        Box::pin(async move {
            let form = Self::form().await?;
            let access = form.guest_access().await?;
            let wording = crate::form::Wording::current().await;
            let (states, mut values) = form.resolve(Operation::Create, values, None, &access, &[], &wording)?;
            let rules = laravel::validation::Rules::new();
            let unique = |_| -> Rule { unreachable!("`Block::form` refuses a unique field") };
            form.validate_resolved(Operation::Create, &states, &mut values, &access, rules, unique)
                .await?;
            form.check_new_tags(Operation::Create, &values, None, &access).await?;
            let block = B::decode(values)?;
            let preview = block.preview().await?;
            Ok(schema::RichEditorBlockPreview {
                config: serde_json::to_value(&block)?,
                preview: preview.into_string(),
            })
        })
    }

    fn stored_preview<'a>(&'a self, config: &'a Value) -> BoxFuture<'a, schema::RichEditorBlockPreview> {
        Box::pin(async move {
            let block = serde_json::from_value::<B>(config.clone()).map_err(|_| laravel::abort(422))?;
            let preview = block.preview().await?;
            Ok(schema::RichEditorBlockPreview {
                config: serde_json::to_value(&block)?,
                preview: preview.into_string(),
            })
        })
    }

    fn render<'a>(&'a self, config: &'a Value) -> BoxFuture<'a, Html> {
        Box::pin(async move {
            let block = serde_json::from_value::<B>(config.clone())?;
            block.render().await
        })
    }
}

/// The records that a rich editor's `@` mentions, which the server searches as the user types: the
/// records of `R`'s resource in the panel, in its query scope, when its policy allows the user to
/// `view_any` them, labelled by a column of `R`.
///
/// ```ignore
/// RichEditor::new(Post::content).mentions(Mentions::new(User::name).searchable_columns([User::name, User::email]))
/// ```
pub struct Mentions<R> {
    options: RecordOptions,
    model: PhantomData<fn() -> R>,
}

impl<R> std::fmt::Debug for Mentions<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Mentions").finish_non_exhaustive()
    }
}

impl<R> Mentions<R> {
    /// The first 50 records whose `title`, which labels each, contains what the user types after `@`.
    pub fn new<T>(title: T) -> Self
    where
        T: ModelColumn<R>,
        T::Value: Searchable,
    {
        Self {
            options: RecordOptions::new(title.name(), crate::form::OPTIONS_LIMIT),
            model: PhantomData,
        }
    }

    /// Searches `columns` in place of the title column, as in
    /// `searchable_columns([User::name, User::email])`.
    pub fn searchable_columns<C>(mut self, columns: impl IntoIterator<Item = C>) -> Self
    where
        C: ModelColumn<R>,
        C::Value: Searchable,
    {
        self.options
            .set_search_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    pub(crate) fn into_options(self) -> RecordOptions {
        self.options
    }
}

impl<R: HasQuery> Mentions<R> {
    /// Narrows the records with `scope`, which takes the query of `R`'s records, in its resource's query
    /// scope, as in `scope(|query| query.filter(User::role.ne(Role::Viewer)))`.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(R::Query) -> R::Query + Send + Sync + 'static,
    {
        self.options.set_scope(scope);
        self
    }

    /// Narrows the records for the panel's user, as [`scope`](Self::scope) does for everyone, as in
    /// `query_with(|query, user: &User| query.filter(User::team_id.eq(user.team_id)))`.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(R::Query, &U) -> R::Query + Send + Sync + 'static,
    {
        self.options.set_modify_query(modify);
        self
    }
}

#[derive(Debug)]
pub(crate) struct MentionSearch {
    pub(crate) model: TypeId,
    pub(crate) options: RecordOptions,
}

/// Stored rich content that [`render`] takes: HTML from a text column, or TipTap's JSON document
/// from a JSON one, as a [`RichEditor`](crate::form::RichEditor) writes them.
pub trait RichContentSource {
    /// The content, or `None` when there is none.
    fn rich_content(&self) -> Option<Source<'_>>;
}

/// Rich content as its column holds it.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Source<'a> {
    /// HTML.
    Html(&'a str),
    /// TipTap's JSON document.
    Json(&'a Value),
}

impl RichContentSource for str {
    fn rich_content(&self) -> Option<Source<'_>> {
        Some(Source::Html(self))
    }
}

impl RichContentSource for String {
    fn rich_content(&self) -> Option<Source<'_>> {
        Some(Source::Html(self))
    }
}

impl RichContentSource for Value {
    fn rich_content(&self) -> Option<Source<'_>> {
        match self {
            Self::Null => None,
            Self::String(html) => Some(Source::Html(html)),
            document => Some(Source::Json(document)),
        }
    }
}

impl<T: RichContentSource> RichContentSource for Option<T> {
    fn rich_content(&self) -> Option<Source<'_>> {
        self.as_ref()?.rich_content()
    }
}

impl<T: RichContentSource + ?Sized> RichContentSource for &T {
    fn rich_content(&self) -> Option<Source<'_>> {
        (**self).rich_content()
    }
}

/// Renders stored rich content as HTML, as a page of the application shows it:
///
/// ```ignore
/// let html = rich_content::render(&post.content)
///     .custom_block::<MeetupCard>()
///     .file_attachments_disk("local")
///     .to_html()
///     .await?;
/// ```
///
/// The content is sanitized with the editor's allow-list first, whatever wrote it. Each custom
/// block that the renderer declares is replaced by its [`render`](CustomBlock::render), and any
/// other dropped; each merge tag by its value from [`merge_tags_with`](RichContentRenderer::merge_tags_with);
/// and each image without a URL, as a private disk's, takes a signed URL of the attachments' disk.
/// A mention shows as the editor shows it: `@` and its label.
pub fn render<S: RichContentSource + ?Sized>(content: &S) -> RichContentRenderer<'_> {
    RichContentRenderer {
        source: content.rich_content(),
        rules: Rules {
            colors: TextColor::defaults()
                .iter()
                .map(|color| color.name().to_owned())
                .collect(),
            mentions: true,
            every_merge_tag: true,
            ..Rules::default()
        },
        colors: TextColor::defaults(),
        merge_tag: None,
        storage: FileStorage::default(),
    }
}

type MergeTagFn<'a> = Box<dyn Fn(&str) -> Option<MergeTagValue> + Send + Sync + 'a>;

/// The rendering of rich content, which [`render`] starts.
pub struct RichContentRenderer<'a> {
    source: Option<Source<'a>>,
    rules: Rules,
    colors: Vec<TextColor>,
    merge_tag: Option<MergeTagFn<'a>>,
    storage: FileStorage,
}

impl<'a> std::fmt::Debug for RichContentRenderer<'a> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RichContentRenderer").finish_non_exhaustive()
    }
}

impl<'a> RichContentRenderer<'a> {
    /// Renders the custom blocks of type `B`.
    pub fn custom_block<B: CustomBlock>(mut self) -> Self {
        self.rules.add_block::<B>();
        self
    }

    /// Replaces each merge tag with `value` of the tag, a `T` decoded from the name the content
    /// stores, as in `merge_tags_with(|tag: SubscriberTag| subscriber.value_of(tag))`. Text is
    /// escaped, and [`Html`] goes in as it is, as a view's items table. A closure that returns both
    /// returns a [`MergeTagValue`]:
    ///
    /// ```ignore
    /// .merge_tags_with(|tag: OrderTag| -> MergeTagValue {
    ///     match tag {
    ///         OrderTag::FirstName => order.first_name.as_str().into(),
    ///         OrderTag::Items => items.clone().into(),
    ///     }
    /// })
    /// ```
    ///
    /// A tag that doesn't decode into a `T` shows as `{{ name }}`.
    pub fn merge_tags_with<T, S, F>(mut self, value: F) -> Self
    where
        T: DeserializeOwned,
        S: Into<MergeTagValue>,
        F: Fn(T) -> S + Send + Sync + 'a,
    {
        self.merge_tag = Some(Box::new(move |name| tag_of(name).map(|tag| value(tag).into())));
        self
    }

    /// Keeps the text colors `colors`, as the editor that wrote the content offers them, in place of
    /// [`TextColor::defaults`].
    pub fn text_colors(mut self, colors: impl IntoIterator<Item = TextColor>) -> Self {
        self.colors = colors.into_iter().collect();
        self.rules.colors = self.colors.iter().map(|color| color.name().to_owned()).collect();
        self
    }

    /// Keeps links with the URL schemes `protocols`, as the editor's
    /// [`link_protocols`](crate::form::RichEditor::link_protocols).
    #[track_caller]
    pub fn link_protocols(mut self, protocols: impl IntoIterator<Item = &'static str>) -> Self {
        self.rules.set_link_protocols(protocols);
        self
    }

    /// Keeps the elements, nodes and marks of the extension `E`, as the editor's
    /// [`extension`](crate::form::RichEditor::extension).
    pub fn extension<E: RichEditorExtension>(mut self) -> Self {
        self.rules.add_extension::<E>();
        self
    }

    /// Gives each image without a URL a URL of the disk named `disk`, which holds the attachments,
    /// as the editor's [`file_attachments_disk`](crate::form::RichEditor::file_attachments_disk).
    pub fn file_attachments_disk(mut self, disk: impl Into<String>) -> Self {
        self.storage.set_disk(disk.into());
        self
    }

    /// Whether the attachments' URLs are public or signed for 30 minutes, as the editor's
    /// [`file_attachments_visibility`](crate::form::RichEditor::file_attachments_visibility).
    pub fn file_attachments_visibility(mut self, visibility: FileVisibility) -> Self {
        self.storage.set_visibility(visibility);
        self
    }

    /// The content's HTML, empty when there is none.
    pub async fn to_html(self) -> laravel::Result<Html> {
        let html = match self.source {
            None => return Ok(Html::default()),
            Some(Source::Html(html)) => html.to_owned(),
            Some(Source::Json(document)) => html::document(document, &self.colors),
        };
        let html = sanitize_html_with(&html, &self.rules);
        let html = replace_nodes(&html, &self.rules, self.merge_tag.as_ref()).await?;
        self.attach_images(html).await.map(Html::raw)
    }

    /// The content's HTML at once, for a place that can't wait, such as a
    /// [`Mailable`](laravel::mail::Mailable)'s `build`.
    ///
    /// # Errors
    ///
    /// When a custom block waits as it renders, such as for the database, or an image for its
    /// disk's signed URL: render with [`to_html`](Self::to_html) before, and hand over the HTML.
    pub fn to_html_sync(self) -> laravel::Result<Html> {
        match pin!(self.to_html()).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(html) => html,
            Poll::Pending => Err(laravel::Error::msg(
                "a custom block or an image of the rich content waits for its HTML, which `to_html_sync` can't: call \
                 `to_html().await`",
            )),
        }
    }

    async fn attach_images(&self, html: String) -> laravel::Result<String> {
        let mut paths = Vec::new();
        rewrite_images(&html, |attributes| {
            let has_src = attributes.iter().any(|(name, _)| name == "src");
            if let Some((_, path)) = attributes.iter().find(|(name, _)| name == "data-id")
                && !has_src
            {
                paths.push(path.clone());
            }
        });
        if paths.is_empty() {
            return Ok(html);
        }
        let mut urls = HashMap::new();
        for path in paths {
            let url = self.storage.url(&path).await?;
            urls.insert(path, url);
        }
        Ok(rewrite_images(&html, |attributes| {
            let url = attributes
                .iter()
                .find(|(name, _)| name == "data-id")
                .and_then(|(_, path)| urls.get(path).cloned());
            if let Some(url) = url
                && !attributes.iter().any(|(name, _)| name == "src")
            {
                attributes.push(("src".to_owned(), url));
            }
        }))
    }
}

/// Replaces each custom block of `html`, sanitized under `rules`, with its [`render`](CustomBlock::render), and each merge
/// tag with its value.
pub(crate) async fn replace_nodes(
    html: &str,
    rules: &Rules,
    merge_tag: Option<&MergeTagFn<'_>>,
) -> laravel::Result<String> {
    let mut rendered = String::with_capacity(html.len());
    // The element that is being skipped, as a block's or a merge tag's own content, and how deep.
    let mut skipping: Option<(&str, usize)> = None;
    for piece in pieces(html) {
        if let Some((name, depth)) = &mut skipping {
            if let Piece::Tag(tag) = piece {
                if tag.starts_with(&format!("</{name}")) {
                    *depth -= 1;
                } else if is_tag(tag, name) {
                    *depth += 1;
                }
            }
            if *depth == 0 {
                skipping = None;
            }
            continue;
        }
        let Piece::Tag(tag) = piece else {
            if let Piece::Text(text) = piece {
                rendered.push_str(text);
            }
            continue;
        };
        let attribute = |key: &str| {
            tag_attributes(tag)?
                .1
                .into_iter()
                .find_map(|(name, value)| (name == key).then_some(value))
        };
        match node_type(tag) {
            Some("customBlock") => {
                if let Some((id, config)) = attribute("data-id").zip(attribute("data-config"))
                    && let Some(block) = rules.block(&id)
                {
                    let config: Value = serde_json::from_str(&config)?;
                    rendered.push_str(block.render(&config).await?.as_str());
                }
                skipping = Some(("div", 1));
            }
            Some("mergeTag") if is_tag(tag, "span") => {
                let name = attribute("data-id").unwrap_or_default();
                match merge_tag.and_then(|value| value(&name)) {
                    Some(MergeTagValue::Html(html)) => rendered.push_str(html.as_str()),
                    Some(MergeTagValue::Text(text)) => rendered.push_str(&escape(&text)),
                    None => rendered.push_str(&escape(&format!("{{{{ {name} }}}}"))),
                }
                skipping = Some(("span", 1));
            }
            _ => rendered.push_str(tag),
        }
    }
    Ok(rendered)
}

#[cfg(test)]
pub(crate) mod tests;
