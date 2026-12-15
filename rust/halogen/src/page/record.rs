//! Record pages: the [`RecordPage`] trait, the page of one record of a resource that the record's
//! sub-navigation lists, with what it shows and how its save goes.

use std::any::TypeId;
use std::future::Future;

use laravel::auth::Access;
use laravel::inertia::Props;
use serde_json::{Map, Value};

use super::form::field_problems;
use super::{denial, has_committed, mounted_record, object, record_page_path, settle, transaction, unique_in};
use crate::action::{ActionResult, Input, form_action};
use crate::form::options::{form_option_labels, form_options, related_models, related_resources};
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{
    FileRules, Form, FormInput, ItemKeys, Operation, StoredFiles, UploadTarget, store_files, upload_rules,
};
use crate::http::PanelUser;
use crate::http::precognition::Precognition;
use crate::http::routes::RECORD_SEGMENTS;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::{self, Icon, SelectOption, Width};
use crate::{ModelResource, RecordAbility, Resource};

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
    type Data: Input;

    /// The page's path segment under its record, such as `seo-preview`.
    const SLUG: &'static str;

    /// The page's heading: words, or a key of a [`Catalog`](crate::i18n::Catalog), which resolves in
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

/// How a record page's save went: its `submit` ran, or another save had changed the record since the
/// page showed it, and nothing was written.
pub(crate) enum Submitted {
    Saved(Box<ActionResult>),
    Conflict(schema::Conflict),
}

/// Where a record's page shows: its path under the panel, such as `posts/12/seo-preview`, its
/// breadcrumbs and the record's sub-navigation, with its badges.
pub(crate) struct RecordFrame {
    pub slug: String,
    pub breadcrumbs: Vec<schema::Breadcrumb>,
    pub sub_navigation: Vec<schema::SubNavigationItem>,
    pub sub_navigation_badges: Option<laravel::inertia::Prop>,
}

/// A record page, with its form built once and its type erased.
pub(crate) trait AnyRecordPage<U>: Send + Sync {
    fn slug(&self) -> &'static str;

    fn label(&self) -> String;

    fn icon(&self) -> Option<Icon>;

    /// What keeps the page from booting, each naming the page under the resource `owner`.
    fn problems(&self, owner: &str) -> Vec<String>;

    /// Whether `user` may open the page on `record`, a record of its resource's model.
    fn allows<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;

    /// The props of the page on `record`, whose version token is `version`, under `frame`'s path,
    /// breadcrumbs and sub-navigation, which its handler renders as `Halogen/Pages/Show`.
    fn show<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        record: ErasedRecord<'static>,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, Props>;

    /// Submits the page's form on the record of `resource` whose route key is `key`: an error when
    /// the user may not submit it, or else how the save went, which its handler answers.
    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        resource: &'a dyn Resource<U>,
        key: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, laravel::Result<Submitted>>;

    /// The options of the select `field` of the page's form on `record` for `user`, which `search` and
    /// `parent` narrow (see [`form_options`]), under the page's `authorize` and `authorize_submit`: a
    /// page without `submit` is a `404`.
    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<U>,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>>;

    /// The rules of the file field at `path` of the page's form on `record`, for which `user` uploads
    /// a file, under the page's `authorize` and `authorize_submit`: a `403` when either denies them or
    /// they may not change the field, and a `404` for a page without `submit` or a path that names no
    /// file field.
    fn upload_rules<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>, path: &'a str)
    -> BoxFuture<'a, FileRules>;

    /// The related models of the page's relationship selects, by field, whose resources serve their
    /// options.
    fn related_models(&self) -> Vec<(&'static str, TypeId)>;
}

/// The record page `P` with its form, built once.
pub(crate) struct RegisteredRecordPage<P: RecordPage> {
    form: Form<P::Data>,
}

impl<P: RecordPage> RegisteredRecordPage<P>
where
    User<P>: PanelUser,
{
    /// Builds the page's form.
    pub(super) fn new() -> Self {
        Self {
            form: P::components(Form::new()),
        }
    }

    /// The page on `record`, `GET {panel}/{resource}/{key}/{slug}`, under its `authorize`: its form
    /// as the user may see it, with the data that `mount` reads from `record`, read-only when it has
    /// no `submit` or its `authorize_submit` denies the user, under the denial's message, and the
    /// labels of the records that its relationship selects hold as `optionLabels`. A form that saves
    /// carries the record's `version`, which its save sends back (D24).
    async fn props(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        record: Model<P>,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> laravel::Result<Props> {
        P::authorize(user, &record).await?.authorize()?;
        let (form, access) = self.form.schema_for(user).await?;
        let data = P::mount(user, &record).await?;
        let submit_denial = match P::HAS_SUBMIT {
            true => denial(P::authorize_submit(user, &record).await?),
            false => None,
        };
        let submit = P::HAS_SUBMIT && submit_denial.is_none();
        let operation = match submit {
            true => Operation::Edit,
            false => Operation::View,
        };
        let schema = schema::Page {
            v: schema::Version,
            slug: frame.slug,
            title: P::heading(user, &record, &data),
            subheading: None,
            form,
            submit,
            submit_label: None,
            submit_denial,
            header_actions: Vec::new(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        };
        let (mut shown, file_urls, entry_urls) = mounted_record(&self.form, operation, data, &access).await?;
        let option_labels = match related_models(&self.form).is_empty() {
            true => None,
            false => Some(form_option_labels(panel, user, &self.form, &shown).await?),
        };
        if let (true, Some(version)) = (submit, version) {
            shown.insert("version".into(), version);
        }
        let mut props = Props::new()
            .with("page", schema)
            .with("record", shown)
            .with("fileUrls", file_urls)
            .with("entryUrls", entry_urls)
            .with("formActions", Map::new())
            .with("isProfile", false)
            .with("headerWidgets", Vec::<Value>::new())
            .with("footerWidgets", Vec::<Value>::new())
            .with("breadcrumbs", frame.breadcrumbs)
            .with("subNavigation", frame.sub_navigation);
        if let Some(labels) = option_labels {
            props.insert("optionLabels", labels);
        }
        if let Some(badges) = frame.sub_navigation_badges {
            props.insert("subNavigationBadges", badges);
        }
        Ok(props)
    }

    /// Submits the form, `PATCH {panel}/{resource}/{key}/{slug}`, on the record of `resource` whose
    /// route key is `key`, under the page's `authorize` and its `authorize_submit`, whose denial is
    /// the outer error, in the panel's database transaction when it has one, or when the input
    /// carries a version. The record is read again and locked there, and authorized again, as an
    /// earlier save left it. When the input carries the `version` that the page showed and the record
    /// changed since, as another save on this page or on the record's edit page left it, nothing is
    /// written and the save is a [`Submitted::Conflict`] with the form's current values to merge, as
    /// an edit page's is (D24). Otherwise the page's `submit` gets the record and the data that the
    /// fields' rules validated, and the files that the form uploaded settle once the transaction has
    /// committed or rolled back. A page without `submit` is a `404`, and a Precognition request
    /// validates the input and submits nothing (D29).
    async fn submit(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        resource: &dyn Resource<User<P>>,
        key: &str,
        mut input: Map<String, Value>,
    ) -> laravel::Result<laravel::Result<Submitted>> {
        let record: Model<P> = resource
            .authorization()
            .owner(user, crate::ResourcePage::View(key))
            .await?
            .downcast()?;
        authorize_submit::<P>(user, &record).await?;
        let sent = input.remove("version");
        let path = record_page_path(resource.identity().slug(), key, P::SLUG);
        // The row stays locked from the check to the write, as an edit page's does.
        let locks = panel.writes.database_transactions || sent.is_some();
        let mut stored = None;
        let submit = async {
            // A save that came first, such as one that changed who may edit the record, is seen here.
            let record: Model<P> = resource.authorization().locked_owner(user, key).await?.downcast()?;
            authorize_submit::<P>(user, &record).await?;
            let data = P::mount(user, &record).await?;
            // Validating isn't saving, so a save since the page opened is no conflict yet.
            if let (Some(sent), Some(current), None) = (
                sent,
                resource
                    .reads()
                    .record_version(&ErasedRecord::new(resource.identity().slug(), &record))?,
                Precognition::current(),
            ) && sent != current
            {
                let access = self.form.schema_for(user).await?.1;
                let (theirs, _, _) = mounted_record(&self.form, Operation::Edit, data, &access).await?;
                return Ok(Submitted::Conflict(schema::Conflict {
                    theirs,
                    version: current,
                }));
            }
            let mounted = object(serde_json::to_value(data)?)?;
            let (data, files) = self.validate(panel, user, &record, &path, input, mounted).await?;
            stored = Some(files);
            P::submit(user, &record, data)
                .await
                .map(|result| Submitted::Saved(Box::new(result)))
        };
        let submitted = transaction(locks, Box::pin(submit)).await;
        settle(stored, has_committed(&submitted)).await?;
        Ok(submitted)
    }

    /// Validates `user`'s `input` against the form on `record`, the page at `path`, starting from
    /// `mounted`, the data that the form started from, as a schema page's save does: its `unique_in`
    /// rules ignore `record`, its relationship selects choose among the records that they offer
    /// `user` in `panel`, and its file fields store the uploads for the page on that record. It
    /// decodes the input into the page's data, with the files that settle once the submit's
    /// transaction ends. A Precognition request stops once its fields are valid.
    async fn validate(
        &self,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        record: &Model<P>,
        path: &str,
        input: Map<String, Value>,
        mounted: Map<String, Value>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let validated = FormInput::validate(
            &self.form,
            Operation::Edit,
            user,
            input,
            Some(&mounted),
            laravel::validation::Rules::new(),
            &[],
            &[],
            unique_in(&self.form, Some(record)),
        )
        .await?;
        let related = related_resources(panel, &self.form);
        validated
            .check_relationships(&self.form, user, &related, Some(&mounted), None)
            .await?;
        Precognition::stop()?;
        let mut values = validated.into_values();
        let stored = Value::Object(mounted.clone());
        let target = UploadTarget::RecordPage(path.to_owned());
        let files = store_files(
            &self.form,
            &target,
            &mut values,
            Some(&stored),
            None,
            &ItemKeys::default(),
        )
        .await?;
        for (name, value) in mounted {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values) {
            Ok(data) => Ok((data, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

/// Whether `user` may submit the record page `P` on `record`, or search and upload for its form: its
/// `authorize`, then its `authorize_submit`. A page without `submit` is a `404`.
async fn authorize_submit<P: RecordPage>(user: &User<P>, record: &Model<P>) -> laravel::Result<()> {
    P::authorize(user, record).await?.authorize()?;
    if !P::HAS_SUBMIT {
        return Err(laravel::abort(404));
    }
    P::authorize_submit(user, record).await?.authorize()
}

impl<P: RecordPage> AnyRecordPage<User<P>> for RegisteredRecordPage<P>
where
    User<P>: PanelUser,
{
    fn slug(&self) -> &'static str {
        P::SLUG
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
            problems.push(format!("{name}'s form: {error}"));
        }
        problems.extend(live_fields_problem(&self.form, &format!("{name}'s form")));
        problems.extend(after_validation_problem(&self.form, &format!("{name}'s form")));
        problems.extend(form_action::form_actions_problem(&self.form, &format!("{name}'s form")));
        if RECORD_SEGMENTS.contains(&P::SLUG) {
            problems.push(format!(
                "{name} takes the path of one of the record's own routes: give it another slug"
            ));
        }
        problems.extend(field_problems(&name, &self.form));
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
        record: ErasedRecord<'static>,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> BoxFuture<'a, Props> {
        Box::pin(async move { self.props(panel, user, record.downcast()?, version, frame).await })
    }

    fn update<'a>(
        &'a self,
        panel: &'a AnyPanel<User<P>>,
        user: &'a User<P>,
        resource: &'a dyn Resource<User<P>>,
        key: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, laravel::Result<Submitted>> {
        Box::pin(self.submit(panel, user, resource, key, input))
    }

    fn options<'a>(
        &'a self,
        panel: &'a AnyPanel<User<P>>,
        user: &'a User<P>,
        record: &'a ErasedRecord<'a>,
        field: &'a str,
        search: Option<&'a str>,
        parent: Value,
    ) -> BoxFuture<'a, Vec<SelectOption>> {
        Box::pin(async move {
            let record = record.downcast_ref()?;
            authorize_submit::<P>(user, record).await?;
            let access = self.form.access(user).await?;
            form_options(panel, user, &self.form, &access, field, search, parent).await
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
            let fields: Vec<_> = self.form.fields().collect();
            upload_rules(&fields, &self.form.access(user).await?, path, Operation::Edit)
        })
    }

    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        related_models(&self.form)
    }
}
