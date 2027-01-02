use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::inertia::Props;
use serde_json::{Map, Value};

use super::form::field_problems;
use super::schema::placed_widget_problems;
use super::{MountedRecord, denial, mounted_record, object, record_page_path, transaction, unique_in};
use crate::action::actions::ActionsSpec;
use crate::action::{ActionResult, Actions, Input, form_action};
use crate::form::options::{
    FieldOptions, OptionsQuery, form_option_labels, form_options, has_option_labels, related_models, related_resources,
};
use crate::form::save_buttons_problem;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FileRules, Form, FormInput, FormSpec, ItemKeys, Operation, StoredFiles, UploadTarget, store_files};
use crate::http::precognition::Precognition;
use crate::http::routes::is_record_segment;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::macro_support::hooked;
use crate::model_type::ModelType;
use crate::panel::AnyPanel;
use crate::resource::engine::record_files::FileHolders;
use crate::resource::{BoxFuture, Conflict, ErasedRecord, Write, outside_trash};
use crate::schema::props::ActionRecord;
use crate::schema::{self, BuiltinActionName, Icon, Width};
use crate::version::{ExpectedVersion, VersionMissing};
use crate::widgets::{WidgetConfiguration, Widgets};
use crate::{ModelResource, PanelUser, RecordAbility, Resource};

/// A page of one record of a resource, such as a post's SEO preview or the contact details of a
/// member of the staff: a form typed by its data, as a [`Page`](super::Page)'s is, that `mount` fills
/// from the record and `submit` writes back to it.
///
/// `#[halogen::page(resource = PostResource)]` goes on the page's `impl RecordPage`:
///
/// ```ignore
/// #[halogen::page(resource = PostResource, navigation_icon = Icon::Search)]
/// impl halogen::RecordPage for SeoPreviewPage {
///     fn components(form: Form<SeoPreview>) -> Form<SeoPreview> {
///         form.components((TextEntry::new(SeoPreview::title), TextEntry::new(SeoPreview::url)))
///     }
///
///     async fn mount(_user: &User, post: &Post) -> laravel::Result<SeoPreview> {
///         Ok(SeoPreview { title: post.title.clone(), url: format!("/posts/{}", post.slug) })
///     }
/// }
/// ```
///
/// The page lives at `{panel}/{resource}/{key}/{slug}` and shows in the record's sub-navigation,
/// which lists it with [`SubNavigation::page`](super::SubNavigation::page). The compiler checks that
/// the page is one of the resource's own: a page of a post can't be listed under a meetup. The record
/// is the one that the resource's query scope gives the user, which its policy lets them view, and
/// the page's [`authorize`](Self::authorize) decides then, by default the policy's `view`. A page
/// without `submit` shows its form read-only, as does one whose
/// [`authorize_submit`](Self::authorize_submit), by default the policy's `update`, denies the user.
///
/// Its form takes what a schema page's does: its selects load their options from
/// `{slug}/fields/{field}/options` under the record, a relationship select's from its related
/// model's resource, its file fields upload for the page on that record, and `unique_in` checks a
/// column, ignoring the record when the column is its model's. Each of them asks the page's
/// `authorize` and `authorize_submit`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a record page",
    label = "no `impl halogen::RecordPage` for this type",
    note = "add `#[halogen::page(resource = PostResource)]` to an `impl halogen::RecordPage for {Self}` block with \
            `fn components` and `fn mount`"
)]
pub trait RecordPage: Send + Sync + 'static {
    /// The resource whose records the page shows.
    type Resource: ModelResource;

    /// The data of the page's form, a struct that derives [`Input`](crate::Input).
    type Data: Input + Sync;

    /// The page's path segment under its record, such as `seo-preview`.
    const SLUG: &'static str;

    /// The page's heading, which resolves in
    /// the request's locale.
    fn title() -> Label;

    /// The text of the page's item in the record's sub-navigation.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The icon of the page's item in the record's sub-navigation.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// Whether the page has a `submit`, without which its form is read-only.
    const HAS_SUBMIT: bool = false;

    /// The page's content width, or the panel's.
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// The policy method that [`authorize`](Self::authorize) checks, as
    /// `#[halogen::page(resource = StaffResource, policy = UserPolicy::view_access)]` names it, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists under the resource and
    /// [`Panel::authorize_with`](crate::Panel::authorize_with) answers for. None for the resource's
    /// policy's `view`, which the resource lists, for a page that authorizes otherwise, and for a
    /// closure, which has no name.
    fn ability() -> Option<crate::PolicyAbility> {
        None
    }

    /// Whether `user` may open the page on `record`: the resource's policy's `view` by default.
    fn authorize(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        <Self::Resource as ModelResource>::check(user, record, RecordAbility::View)
    }

    /// The page's form.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The form's data, read from `record`.
    fn mount(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Self::Data>> + Send;

    /// Writes `data`, which the fields' rules validated, to `record`.
    fn submit(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: Self::Data,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, record, data);
        async { Err(laravel::abort(404)) }
    }

    /// The page's own [`authorize_submit`](Self::authorize_submit), as `#[halogen::page]` names it
    /// when the page declares one, `ContactDetailsPage::authorize_submit`, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists under the resource and
    /// [`Panel::authorize_with`](crate::Panel::authorize_with) answers for. None for the default,
    /// the resource's policy's `update`, which the resource lists.
    fn submit_ability() -> Option<crate::PolicyAbility> {
        None
    }

    /// Whether `user` may submit the page's form on `record`: the resource's policy's `update` by
    /// default. A denial shows the form read-only, under its message.
    fn authorize_submit(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        <Self::Resource as ModelResource>::check(user, record, RecordAbility::Update)
    }

    /// The page's heading for `user` on `record`: its [`title`](Self::title) by default.
    fn heading(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: &Self::Data,
    ) -> String {
        let _ = (user, record, data);
        Self::title().text()
    }

    /// The text under the page's heading for `user` on `record`: none by default.
    fn subheading(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: &Self::Data,
    ) -> Option<String> {
        let _ = (user, record, data);
        None
    }

    /// The actions in the page's header, built on `actions`, which run on the record as those of the
    /// View page's header do: `actions.add::<ResendLabel>()`, where `ResendLabel` is an
    /// [`Action`](crate::Action) of the record's model, or a link with
    /// [`add_url`](crate::action::Actions::add_url). Each asks its own policy, whatever the page's
    /// [`authorize`](Self::authorize) says. None by default.
    fn header_actions(actions: Actions<Self::Resource>) -> Actions<Self::Resource> {
        actions
    }

    /// The widgets above the page's content, built on `widgets`, which read the record as those of its
    /// View page do. None by default.
    fn header_widgets(
        widgets: Widgets<<Self::Resource as ModelResource>::User>,
    ) -> Widgets<<Self::Resource as ModelResource>::User> {
        widgets
    }

    /// The widgets below the page's content, as [`header_widgets`](Self::header_widgets) are above it.
    /// None by default.
    fn footer_widgets(
        widgets: Widgets<<Self::Resource as ModelResource>::User>,
    ) -> Widgets<<Self::Resource as ModelResource>::User> {
        widgets
    }

    /// The label of the form's submit button for `user` on `record`, which says what submitting does, such as "Save the
    /// count": "Save changes" by default.
    fn submit_label(
        user: &<Self::Resource as ModelResource>::User,
        record: &<Self::Resource as ModelResource>::Model,
        data: &Self::Data,
    ) -> Option<String> {
        let _ = (user, record, data);
        None
    }

    /// The page's URL on `record`, as in `SeoPreviewPage::url(&post)`.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the resource.
    fn url(record: &<Self::Resource as ModelResource>::Model) -> laravel::Result<String>
    where
        Self: Sized,
    {
        let record = <Self::Resource as ModelResource>::page_url(crate::ResourcePage::View(record))?;
        Ok(format!("{record}/{}", Self::SLUG))
    }
}

type User<P> = <<P as RecordPage>::Resource as ModelResource>::User;
type Model<P> = <<P as RecordPage>::Resource as ModelResource>::Model;

pub(crate) enum Submitted {
    Saved(Box<ActionResult>),
    Conflict(Conflict),
}

pub(crate) struct RecordFrame {
    pub slug: String,
    pub key: String,
    pub breadcrumbs: Vec<schema::Breadcrumb>,
    pub sub_navigation: Vec<schema::SubNavigationItem>,
    pub sub_navigation_badges: Option<laravel::inertia::Prop>,
}

pub(crate) trait AnyRecordPage<U>: Send + Sync {
    fn slug(&self) -> &'static str;

    fn ability(&self) -> Option<crate::PolicyAbility>;

    fn submit_ability(&self) -> Option<crate::PolicyAbility>;

    fn page_type(&self) -> TypeId;

    fn label(&self) -> String;

    fn icon(&self) -> Option<Icon>;

    fn problems(&self, owner: &str) -> Vec<String>;

    fn allows<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;

    fn show<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        record: ErasedRecord<'static>,
        version: Option<String>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, Props>;

    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        key: &'a str,
        write: Write,
    ) -> BoxFuture<'a, laravel::Result<Submitted>>;

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
        field: &'a str,
        query: OptionsQuery,
    ) -> BoxFuture<'a, FieldOptions>;

    fn upload_rules<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>, path: &'a str)
    -> BoxFuture<'a, FileRules>;

    fn related_models(&self) -> Vec<(&'static str, ModelType)>;

    fn form(&self) -> &FormSpec;

    fn header_actions(&self) -> &ActionsSpec<U>;

    fn header_widgets(&self) -> &[WidgetConfiguration<U>];

    fn footer_widgets(&self) -> &[WidgetConfiguration<U>];
}

pub(crate) struct RegisteredRecordPage<P: RecordPage> {
    form: FormSpec,
    actions: ActionsSpec<User<P>>,
    header_widgets: Vec<WidgetConfiguration<User<P>>>,
    footer_widgets: Vec<WidgetConfiguration<User<P>>>,
    page: PhantomData<fn() -> P>,
}

impl<P: RecordPage> RegisteredRecordPage<P>
where
    User<P>: PanelUser,
{
    pub(super) fn new() -> Self {
        Self {
            form: P::components(Form::new()).into(),
            actions: P::header_actions(Actions::new()).into(),
            header_widgets: P::header_widgets(Widgets::new()).into_vec(),
            footer_widgets: P::footer_widgets(Widgets::new()).into_vec(),
            page: PhantomData,
        }
    }

    async fn props(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        resource: &dyn Resource<User<P>>,
        erased: ErasedRecord<'static>,
        version: Option<String>,
        frame: RecordFrame,
    ) -> laravel::Result<Props> {
        let record: &Model<P> = erased.downcast_ref()?;
        P::authorize(user, record).await?.authorize()?;
        let header = resource.actions().header_on(user, &self.actions, &erased).await?;
        let (form, access) = self.form.schema_for(user).await?;
        let data = P::mount(user, record).await?;
        let submit_denial = if P::HAS_SUBMIT {
            denial(submit_access::<P>(user, record).await?)
        } else {
            None
        };
        let submit = P::HAS_SUBMIT && submit_denial.is_none();
        let operation = if submit { Operation::Edit } else { Operation::View };
        let schema = schema::Page {
            v: schema::Version,
            slug: frame.slug,
            title: P::heading(user, record, &data),
            subheading: P::subheading(user, record, &data),
            form,
            submit,
            submit_label: P::submit_label(user, record, &data),
            submit_denial,
            header_actions: header.actions,
            max_content_width: P::MAX_CONTENT_WIDTH,
        };
        let MountedRecord {
            record: mut shown,
            file_urls,
            download_urls,
            file_details,
            entry_urls,
        } = mounted_record(&self.form, operation, data, &access).await?;
        let option_labels = if has_option_labels(&self.form) {
            Some(form_option_labels(Some(panel), user, &self.form, &shown, operation).await?)
        } else {
            None
        };
        if let (true, Some(version)) = (submit, version) {
            shown.insert(schema::RECORD_VERSION.into(), version.into());
        }
        let mut props = Props::new()
            .with(
                "iconNodes",
                icon_nodes::of(&(&schema, &header.states, &frame.sub_navigation)),
            )
            .with("record", shown)
            .with("fileUrls", file_urls)
            .with("downloadUrls", download_urls)
            .with("entryUrls", entry_urls)
            .with("formActions", Map::new())
            .with("isProfile", false)
            .with("breadcrumbs", frame.breadcrumbs)
            .with("subNavigation", frame.sub_navigation);
        if !schema.header_actions.is_empty() {
            let identity = resource.identity();
            props = props.with("actionStates", header.states).with(
                "actionRecord",
                ActionRecord {
                    resource: identity.slug().to_owned(),
                    key: frame.key,
                    title: identity.record_title(&erased)?,
                    model_label: identity.model_label(),
                },
            );
            props.extend(header.badges.prop());
        }
        props.insert("page", schema);
        if let Some(labels) = option_labels {
            props.insert("optionLabels", labels);
        }
        if let Some(details) = file_details {
            props.insert("fileDetails", details);
        }
        if let Some(badges) = frame.sub_navigation_badges {
            props.insert("subNavigationBadges", badges);
        }
        Ok(props)
    }

    // The form's uploads settle once the transaction has committed or rolled back.
    async fn submit(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        resource: &dyn Resource<User<P>>,
        key: &str,
        mut write: Write,
    ) -> laravel::Result<laravel::Result<Submitted>> {
        let owner = resource
            .authorization()
            .owner(user, crate::ResourcePage::View(key))
            .await?;
        let record: Model<P> = outside_trash(resource, owner)?.downcast()?;
        authorize_submit::<P>(user, &record).await?;
        // Validating isn't saving, so a save since the page opened is no conflict yet.
        let expected = match write.check {
            Some(_) => ExpectedVersion::Any,
            None => std::mem::take(&mut write.version),
        };
        let path = record_page_path(resource.identity().slug(), key, P::SLUG);
        // The row stays locked from the check to the write, as an edit page's does.
        let locks = panel.writes.database_transactions || expected.is_compared();
        let mut stored = StoredFiles::default();
        let submit = async {
            // A save that came first, such as one that changed who may edit the record, is seen here.
            let owner = resource.authorization().locked_owner(user, key).await?;
            let record: Model<P> = outside_trash(resource, owner)?.downcast()?;
            authorize_submit::<P>(user, &record).await?;
            let data = P::mount(user, &record).await?;
            let current = match expected {
                ExpectedVersion::Any => None,
                _ => {
                    let record = ErasedRecord::new(resource.identity().slug(), &record);
                    resource.reads().record_version(&record).await?
                }
            };
            if current.is_some() && expected == ExpectedVersion::Missing {
                return Err(VersionMissing::error());
            }
            if let Some(current) = current.filter(|current| !expected.allows(current)) {
                let access = self.form.schema_for(user).await?.1;
                let theirs = mounted_record(&self.form, Operation::Edit, data, &access).await?;
                return Ok(Submitted::Conflict(Conflict::new(theirs.record, current)));
            }
            let mounted = object(serde_json::to_value(data)?)?;
            let (data, values, files) = self
                .validate(panel, user, &record, &path, write, mounted.clone())
                .await?;
            stored = files;
            let result = P::submit(user, &record, data).await?;
            // The save is the record's update: what the submit wrote of it, read again, and the page's own fields.
            let after = resource.authorization().locked_owner(user, key).await?;
            let before = ErasedRecord::new(resource.identity().slug(), &record);
            let changes = super::changes(&self.form, Some(&mounted), &values);
            resource
                .actions()
                .record_page_saved(user, &before, &after, changes)
                .await?;
            Ok(Submitted::Saved(Box::new(result)))
        };
        let submitted = transaction(locks, Box::pin(submit)).await;
        stored.settle(&submitted).await;
        Ok(submitted)
    }

    async fn validate(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        record: &Model<P>,
        path: &str,
        write: Write,
        mounted: Map<String, Value>,
    ) -> laravel::Result<(P::Data, Map<String, Value>, StoredFiles)> {
        let validated = FormInput::validate(
            &self.form,
            Operation::Edit,
            user,
            write,
            Some(&mounted),
            laravel::validation::Rules::new(),
            &[],
            unique_in(&self.form, Some(record)),
        )
        .await?;
        let related = related_resources(panel, &self.form);
        validated
            .check_relationships(&self.form, user, &related, Some(&mounted), None, Operation::Edit)
            .await?;
        Precognition::stop(validated.check())?;
        let mut values = validated.into_values();
        let stored = Value::Object(mounted.clone());
        let target = UploadTarget::RecordPage(path.to_owned());
        let mut files = store_files(
            &self.form,
            &target,
            &mut values,
            Some(&stored),
            None,
            &ItemKeys::default(),
        )
        .await?;
        files.keep_held(FileHolders::of(panel.edit_forms()));
        for (name, value) in mounted {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values.clone()) {
            Ok(data) => Ok((data, values, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

async fn authorize_submit<P: RecordPage>(user: &User<P>, record: &Model<P>) -> laravel::Result<()> {
    P::authorize(user, record).await?.authorize()?;
    if !P::HAS_SUBMIT {
        return Err(laravel::abort(404));
    }
    submit_access::<P>(user, record).await?.authorize()
}

// The page's `authorize_submit`, after the panel's hooks when the page declares one.
async fn submit_access<P: RecordPage>(user: &User<P>, record: &Model<P>) -> laravel::Result<Access> {
    hooked(
        P::submit_ability(),
        Some(user),
        Box::pin(P::authorize_submit(user, record)),
    )
    .await
}

impl<P: RecordPage> AnyRecordPage<User<P>> for RegisteredRecordPage<P>
where
    User<P>: PanelUser,
{
    fn slug(&self) -> &'static str {
        P::SLUG
    }

    fn ability(&self) -> Option<crate::PolicyAbility> {
        P::ability()
    }

    fn submit_ability(&self) -> Option<crate::PolicyAbility> {
        P::submit_ability().filter(|_| P::HAS_SUBMIT)
    }

    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn label(&self) -> String {
        P::navigation_label().text()
    }

    fn icon(&self) -> Option<Icon> {
        P::NAVIGATION_ICON
    }

    fn problems(&self, owner: &str) -> Vec<String> {
        let name = format!("{owner}'s record page `{}`", P::SLUG);
        let mut problems = Vec::new();
        if let Err(error) = self.form.check(&[]) {
            problems.push(self.form.problem(&format!("{name}'s form"), &error));
        }
        problems.extend(live_fields_problem(&self.form, &format!("{name}'s form")));
        problems.extend(after_validation_problem(&self.form, &format!("{name}'s form")));
        problems.extend(form_action::form_actions_problem(&self.form, &format!("{name}'s form")));
        problems.extend(save_buttons_problem(&self.form, &format!("{name}'s form")));
        if is_record_segment(P::SLUG) {
            problems.push(format!(
                "{name} takes the path of one of the record's own routes: give it another slug"
            ));
        }
        problems.extend(field_problems(&name, &self.form));
        for builtin in [BuiltinActionName::Export, BuiltinActionName::Import] {
            if self.actions.has_builtin(builtin) {
                problems.push(format!(
                    "{name}'s `header_actions` shows the {0}, which only the list's header and the table's toolbar can \
                     show: move `add_{0}()` to `index_header_actions` or `toolbar_actions`",
                    builtin.as_str(),
                ));
            }
        }
        problems.extend(placed_widget_problems(
            &name,
            &self.header_widgets,
            &self.footer_widgets,
        ));
        problems
    }

    fn allows<'a>(&'a self, user: &'a User<P>, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let record = record.downcast_ref()?;
            Ok(P::authorize(user, record).await?.allowed())
        })
    }

    fn show<'a>(
        &'a self,
        panel: &'a AnyPanel<User<P>>,
        user: &'a User<P>,
        resource: &'a dyn Resource<User<P>>,
        record: ErasedRecord<'static>,
        version: Option<String>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, Props> {
        Box::pin(self.props(panel, user, resource, record, version, frame))
    }

    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<User<P>>,
        user: &'a User<P>,
        resource: &'a dyn Resource<User<P>>,
        key: &'a str,
        write: Write,
    ) -> BoxFuture<'a, laravel::Result<Submitted>> {
        Box::pin(self.submit(panel, user, resource, key, write))
    }

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<User<P>>,
        user: &'a User<P>,
        record: &'a ErasedRecord<'a>,
        field: &'a str,
        query: OptionsQuery,
    ) -> BoxFuture<'a, FieldOptions> {
        Box::pin(async move {
            let record = record.downcast_ref()?;
            authorize_submit::<P>(user, record).await?;
            let access = self.form.field_access(user).await?;
            form_options(panel, user, &self.form, (&access, Operation::Edit), field, query).await
        })
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a User<P>,
        record: &'a ErasedRecord<'a>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            let record = record.downcast_ref()?;
            authorize_submit::<P>(user, record).await?;
            self.form.upload_rules(user, path, Operation::Edit).await
        })
    }

    fn related_models(&self) -> Vec<(&'static str, ModelType)> {
        related_models(&self.form)
    }

    fn form(&self) -> &FormSpec {
        &self.form
    }

    fn header_actions(&self) -> &ActionsSpec<User<P>> {
        &self.actions
    }

    fn header_widgets(&self) -> &[WidgetConfiguration<User<P>>] {
        &self.header_widgets
    }

    fn footer_widgets(&self) -> &[WidgetConfiguration<User<P>>] {
        &self.footer_widgets
    }
}
