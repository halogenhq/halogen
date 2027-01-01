use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;

use halogen::action::{Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction};
use halogen::cluster::ClusterInfo;
use halogen::form::{Form, FormData, KeyValue, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use halogen::{
    Action, ActionDefinition, ActionResult, Cluster, Icon, Input, ModelResource, Placement, ResourceConfiguration,
    ResourcePage,
};
use laravel::auth::Access;
use laravel::db::{self, Builder, Json, col};
use laravel::lang;
use laravel::model::Model;
use laravel::str::Str;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_tags::{Config, TagModel};

use crate::{TagsModel, TagsPlugin, TagsUser, types};

/// The page of one type's tags, which [`TagsPlugin::page`](crate::TagsPlugin::page) adds to the panel: the tags with
/// how many records carry them, in the order that Spatie keeps, where the users whom [`TagsUser::can_manage_tags`]
/// lets add a tag, rename one in each language, put the tags in order and delete one, which takes it off every record.
/// Under a tenant it lists the tenant's own tags of the type, unless the plugin shares the type.
///
/// ```ignore
/// TagsPage::of_type("topic").model_label("topic").plural_model_label("topics").navigation_label("Topics")
/// ```
#[derive(Clone)]
pub struct TagsPage {
    tag_type: Option<String>,
    pub(crate) shared: bool,
    slug: String,
    model_label: Label,
    plural_model_label: Label,
    navigation_label: Label,
    placement: Placement,
    cluster: Option<&'static str>,
    navigation_sort: Option<i32>,
}

impl Default for TagsPage {
    fn default() -> Self {
        Self::untyped()
    }
}

impl TagsPage {
    /// The page of the tags of `tag_type`, such as `topic`, at `{panel}/topic-tags` and named "topic tags" unless its
    /// setters say otherwise.
    pub fn of_type(tag_type: impl Into<String>) -> Self {
        let tag_type = tag_type.into();
        Self {
            slug: format!("{}-tags", tag_type.kebab()),
            model_label: Label::with(":type tag", &[("type", &tag_type)]),
            plural_model_label: Label::with(":type tags", &[("type", &tag_type)]),
            navigation_label: Label::with(":type Tags", &[("type", &tag_type.headline())]),
            ..Self::of(Some(tag_type))
        }
    }

    /// The page of the tags without a type, at `{panel}/tags`.
    pub fn untyped() -> Self {
        Self::of(None)
    }

    fn of(tag_type: Option<String>) -> Self {
        Self {
            tag_type,
            shared: false,
            slug: "tags".to_owned(),
            model_label: "tag".into(),
            plural_model_label: "tags".into(),
            navigation_label: "Tags".into(),
            placement: Placement::default(),
            cluster: None,
            navigation_sort: None,
        }
    }

    /// The page's URL segment in place of `{type}-tags`, one segment in kebab case, such as `topics`.
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = slug.into();
        self
    }

    /// The name of one of the type's tags, such as `topic`.
    pub fn model_label(mut self, label: impl Into<Label>) -> Self {
        self.model_label = label.into();
        self
    }

    /// The name of several of the type's tags, such as `topics`, as in "10 topics".
    pub fn plural_model_label(mut self, label: impl Into<Label>) -> Self {
        self.plural_model_label = label.into();
        self
    }

    /// The label of the page's navigation item, such as `Topics`, in place of "Topic Tags".
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.navigation_label = label.into();
        self
    }

    /// Files the page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self.cluster = Some(C::SLUG);
        self
    }

    /// Files the page's navigation item under the application's sidebar `group` outside a cluster.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }

    /// The place of the page's navigation item among its group's.
    pub fn navigation_sort(mut self, sort: i32) -> Self {
        self.navigation_sort = Some(sort);
        self
    }

    pub(crate) fn tag_type(&self) -> Option<&str> {
        self.tag_type.as_deref()
    }

    // Where the page's URL ends.
    fn path(&self) -> String {
        match self.cluster {
            Some(cluster) => format!("/{cluster}/{}", self.slug),
            None => format!("/{}", self.slug),
        }
    }

    fn stored_type(&self) -> Option<String> {
        types::stored(self.tag_type.as_deref(), self.shared)
    }
}

impl ResourceConfiguration for TagsPage {
    fn slug(&self) -> Option<&str> {
        Some(&self.slug)
    }

    fn model_label(&self) -> Option<Label> {
        Some(self.model_label.clone())
    }

    fn plural_model_label(&self) -> Option<Label> {
        Some(self.plural_model_label.clone())
    }

    fn navigation_label(&self) -> Option<Label> {
        Some(self.navigation_label.clone())
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        ResourceConfiguration::cluster(&self.placement)
    }

    fn navigation_group(&self) -> Option<Label> {
        ResourceConfiguration::navigation_group(&self.placement)
    }

    fn navigation_sort(&self) -> Option<i32> {
        self.navigation_sort
    }
}

/// Who manages a type's tags: the users whom [`TagsUser::can_manage_tags`] lets. Nobody edits a
/// tag past its names, which [`RenameTag`] changes.
pub struct TagPolicy;

impl TagPolicy {
    pub fn view_any<U: TagsUser>(user: &U) -> Access {
        manages(user)
    }

    pub fn create<U: TagsUser>(user: &U) -> Access {
        manages(user)
    }

    pub fn update<U: TagsUser, T>(_user: &U, _tag: &T) -> Access {
        Access::deny(lang::get!("The page changes a tag's names alone."))
    }

    pub fn delete<U: TagsUser, T>(user: &U, _tag: &T) -> Access {
        manages(user)
    }

    pub fn reorder<U: TagsUser>(user: &U) -> Access {
        manages(user)
    }

    pub fn rename<U: TagsUser, T>(user: &U, _tag: &T) -> Access {
        manages(user)
    }
}

fn manages<U: TagsUser>(user: &U) -> Access {
    if user.can_manage_tags() {
        Access::allow()
    } else {
        Access::deny(lang::get!("You can't manage the tags."))
    }
}

/// What the page's New button asks for. A column of the tag has the name `name`.
#[derive(Input, Serialize, Deserialize)]
pub struct NewTag {
    pub tag_name: String,
}

/// A type's tags, with how many records carry each, in their order, of Spatie's `Tag` or the application's own tag
/// model.
#[halogen::resource(
    model = T,
    policy = TagPolicy,
    without_tenant_scope,
    simple,
    without_edit_page,
    input = NewTag,
    navigation_icon = Icon::Tags,
    configuration = TagsPage
)]
impl<U: TagsUser, T: TagsModel> halogen::ResourceHooks for TagResource<U, T> {
    /// The type's tags alone: the request's tenant's own, unless the type is shared.
    fn query(query: Builder<T>, _user: Option<&U>, page: &TagsPage) -> Builder<T> {
        query.filter(T::TYPE.eq(page.stored_type()))
    }

    /// A tag goes by its name in the reader's language, in a delete's confirmation and its toast.
    fn record_title(tag: &T) -> String {
        name_of(tag, &halogen::i18n::locale())
    }

    fn form(form: Form<T>) -> Form<T> {
        form.components((TextInput::new(NewTag::tag_name)
            .label("Name")
            .required()
            .max_length(255),))
    }

    /// Every tag on one page, in Spatie's order, which a drag changes. A search looks in the names of the reader's
    /// locale.
    fn table(table: Table<T>) -> Table<T> {
        table
            .columns((
                TextColumn::computed("name", |tag: &T| name_of(tag, &halogen::i18n::locale())).label("Name"),
                TextColumn::loaded("records", |tag: &T| *<T as Model>::META.key.get(tag), carried).label("Records"),
            ))
            .search_with(|query: Builder<T>, _user: &U, search: &str| {
                let name = format!("{}->{}", T::NAME.name(), halogen::i18n::locale());
                query.filter(col(name).contains(search))
            })
            .reorderable(T::ORDER)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<RenameTag<U, T>>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }

    /// Names the tag in the reader's language, as a field does. [`RenameTag`] names it in the others.
    async fn create_record(_data: FormData<T>, input: &NewTag, _user: &U) -> laravel::Result<T> {
        // The hook takes no configuration, and the request's URL tells which page it is.
        let url = <Self as ModelResource>::page_url(ResourcePage::Index)?;
        let page = halogen::plugin::<TagsPlugin<T>>()
            .await?
            .pages()
            .filter(|page| url.ends_with(&page.path()))
            .max_by_key(|page| page.path().len())
            .ok_or_else(|| laravel::abort(404))?;
        let (locale, tag_type) = (halogen::i18n::locale(), page.stored_type());
        let tags = spatie_tags::Tags::for_model::<T>(locale.as_str())?;
        if tags.matching(&input.tag_name, tag_type.as_deref()).exists().await? {
            let mut errors = InvalidInput::new();
            errors.add(
                "tag_name",
                lang::get!(
                    "Another tag of this type is named :name in `:language`.",
                    name = input.tag_name,
                    language = locale
                ),
            );
            return Err(errors.into());
        }
        tags.create(json!({ locale: input.tag_name }), tag_type.as_deref())
            .await
    }

    // The page has no edit form, and `RenameTag` renames a tag.
    async fn save_record(tag: T, _data: FormData<T>, _input: &NewTag, _user: &U) -> laravel::Result<T> {
        Ok(tag)
    }
}

/// The tag's name for a reader in `locale`, or in the first locale that has one.
pub(crate) fn name_of<T: TagModel>(tag: &T, locale: &str) -> String {
    let names = &T::NAME.get(tag).0;
    names
        .get(locale)
        .or_else(|| names.as_object().and_then(|names| names.values().next()))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// How many records carry each of the tags whose keys are `ids`.
async fn carried(ids: Vec<i64>) -> laravel::Result<HashMap<i64, i64>> {
    let config = laravel::config().get::<Config>().cloned().unwrap_or_default();
    let counts: Vec<(i64, i64)> = db::table(config.table.as_str())
        .select(("tag_id", col("*").count().alias("records")))
        .filter(col("tag_id").is_in(ids))
        .group_by(["tag_id"])
        .get()
        .await?;
    Ok(counts.into_iter().collect())
}

/// Renames a tag in each language that its modal names, and names it in another: the reader's own starts the list.
/// A blank name keeps the tag's name in that language, and a name that another tag of the type has in that language
/// is refused.
#[derive(Action)]
pub struct RenameTag<U, T>(PhantomData<fn() -> (U, T)>);

/// The tag's names by language, as `{"en": "Rust", "vi": "Rust"}`.
#[derive(Input, Serialize, Deserialize)]
pub struct RenameTagInput {
    pub names: Json<BTreeMap<String, String>>,
}

impl<U: TagsUser, T: TagsModel> Action for RenameTag<U, T> {
    type Model = T;
    type User = U;
    type Input = RenameTagInput;

    fn definition(definition: ActionDefinition<T, RenameTagInput>) -> ActionDefinition<T, RenameTagInput> {
        definition
            .label("Rename")
            .icon(Icon::Languages)
            .schema((KeyValue::new(RenameTagInput::names)
                .label("Names")
                .key_label("Language")
                .value_label("Name")
                .key_placeholder("vi")
                .without_deleting()
                .without_editing_keys(),))
            .fill_with(|tag: &T, _: &U| {
                let mut names: BTreeMap<String, String> = T::NAME
                    .get(tag)
                    .0
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(locale, name)| Some((locale.clone(), name.as_str()?.to_owned())))
                    .collect();
                names.entry(halogen::i18n::locale()).or_default();
                RenameTagInput { names: Json(names) }
            })
            .modal_heading("Rename the tag")
            .modal_description("Name it in each language that its readers use. A blank name keeps the one it has.")
            .modal_submit_action_label("Rename")
    }

    async fn authorize(user: &U, tag: &T) -> laravel::Result<Access> {
        Ok(TagPolicy::rename(user, tag))
    }

    async fn handle(tag: &mut T, _user: &U, input: RenameTagInput) -> laravel::Result<ActionResult> {
        let renamed: Vec<(String, String)> = input
            .names
            .0
            .into_iter()
            .map(|(locale, name)| (locale, name.trim().to_owned()))
            .filter(|(locale, name)| {
                !name.is_empty() && T::NAME.get(tag).0.get(locale).and_then(Value::as_str) != Some(name)
            })
            .collect();
        let mut errors = InvalidInput::new();
        let key = <T as Model>::META.key;
        for (locale, name) in &renamed {
            if !is_locale(locale) {
                errors.add(
                    "names",
                    lang::get!(
                        "`:language` isn't a language tag, such as `en` or `pt-BR`.",
                        language = locale
                    ),
                );
                continue;
            }
            let taken = spatie_tags::Tags::for_model::<T>(locale.as_str())?
                .matching(name, T::TYPE.get(tag).as_deref())
                .filter(col(key.name()).ne(*key.get(tag)))
                .exists()
                .await?;
            if taken {
                errors.add(
                    "names",
                    lang::get!(
                        "Another tag of this type is named :name in `:language`.",
                        name = name,
                        language = locale
                    ),
                );
            }
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }
        for (locale, name) in renamed {
            spatie_tags::Tags::for_model::<T>(locale)?.rename(tag, &name).await?;
        }
        Ok(ActionResult::success(lang::get!("Tag renamed.")))
    }
}

/// A language tag as Spatie keeps one in a JSON path: letters, digits, dashes and underscores.
fn is_locale(locale: &str) -> bool {
    !locale.is_empty()
        && locale
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
