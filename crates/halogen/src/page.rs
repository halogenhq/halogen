//! Schema pages: the [`Page`] trait, which `#[halogen::page]` implements, the [`PanelPage`] that it
//! shares with a custom page, and the registered pages that the panel routes to.

use std::any::{Any, TypeId};
use std::future::Future;

use laravel::auth::Access;
use laravel::routing::Router;
use serde_json::{Map, Value};

use crate::action::{ActionResult, Input, PageActions, form_action};
use crate::form::state::live_fields_problem;
use crate::form::{FileRules, Form, FormInput, Operation, StoredFiles, UploadTarget, store_files, upload_rules};
use crate::http::PanelUser;
use crate::http::handlers::{form_action_runs, page_action_runs, pages};
use crate::http::precognition::{HandlePrecognitiveRequests, Precognition};
use crate::navigation::Badge;
use crate::options::HasLabel;
use crate::resource::BoxFuture;
use crate::schema::{self, Icon, Version, Width};

/// A schema page: a page of the panel besides the resources', such as its settings, built from the
/// same fields, entries and layouts as a resource's form, which needs no Node in the host.
///
/// `#[halogen::page]` implements [`Page`] for an `impl` block:
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Profile {
///     pub name: String,
///     pub email: String,
/// }
///
/// #[halogen::page(slug = "profile", policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Profile> {
///         Ok(Profile { name: user.name.clone(), email: user.email.clone() })
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).page::<ProfilePage>()
/// ```
///
/// The page lives at `{panel}/{slug}`, renders as `Halogen/Pages/Show` inside the panel's layout and
/// has an item in the sidebar. Its form is typed by its data, a struct that derives
/// [`Input`](crate::Input): `mount` fills it, and `submit` receives it validated by the fields' rules.
/// A page without `mount` starts from its fields' defaults, and one without `submit` shows its form
/// read-only. A singular resource, such as the user's own profile or an application's settings, is a
/// page whose `mount` reads the record and whose `submit` writes it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a panel page",
    label = "no `impl halogen::Page` for this type",
    note = "add `#[halogen::page(slug = \"..\", policy = ..)]` to an `impl {Self}` block with `fn components`"
)]
pub trait Page: PanelPage {
    /// What the page's form holds: a struct that derives `halogen::Input`, or `()` for a page without
    /// fields.
    type Data: Input;

    /// The page's heading and the title of its browser tab.
    const TITLE: &'static str;

    /// The label of its sidebar item, its title unless set.
    const NAVIGATION_LABEL: &'static str = Self::TITLE;

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Newsroom)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// Whether the sidebar has an item for the page.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// Whether the page submits its form, to [`submit`](Self::submit).
    const HAS_SUBMIT: bool = false;

    /// How wide the page's content is at most, as in `max_content_width = Width::Full` on
    /// `#[halogen::page]`, or the panel's [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open or submit the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The page's form, built on `form`, as a resource's `form` builds on the form it is given.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The data that the form starts from for `user`. `None`, by default, starts it from its fields'
    /// defaults.
    fn mount(user: &Self::User) -> impl Future<Output = laravel::Result<Option<Self::Data>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The badge of its item for `user`, such as a count, which loads after the page: `None`, by
    /// default, for no badge, or a future of the badge, which may still find none:
    ///
    /// ```ignore
    /// fn navigation_badge(user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
    ///     Some(async move { Ok(Some(Badge::new(count(user).await?))) })
    /// }
    /// ```
    fn navigation_badge(user: &Self::User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        let _ = user;
        None::<std::future::Ready<laravel::Result<Option<Badge>>>>
    }

    /// The actions in the page's header, built on `actions`: `actions.add::<RegenerateApiToken>()`,
    /// where `RegenerateApiToken` implements [`PageAction<Self>`](crate::action::PageAction). None by default.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// Handles the form's validated `data`: the toast that the result names, or else "Saved.", and the
    /// page it leads to, or else the page itself. A client error such as `laravel::abort_with(409, "..")`
    /// shows its message as a danger toast, and the form keeps what the user typed.
    fn submit(user: &Self::User, data: Self::Data) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, data);
        async { Err(laravel::abort(405)) }
    }
}

/// A page of the panel, a schema [`Page`] or a [`CustomPage`](crate::custom::CustomPage): what the
/// actions in its header ([`PageAction`](crate::action::PageAction)) know of it, so that an action is
/// the same type whichever kind of page shows it. `#[halogen::page]` implements it for a schema page,
/// and every custom page has it from its `CustomPage`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a page of the panel",
    label = "no `impl halogen::Page` or `impl halogen::custom::CustomPage` for this type",
    note = "add `#[halogen::page(..)]` to an `impl {Self}` block, or implement `halogen::custom::CustomPage`"
)]
pub trait PanelPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The page's path segment under the panel, such as `settings`.
    const SLUG: &'static str;
}

/// A page that [`Panel::page`](crate::Panel::page) registered, with its form built once and its type
/// erased.
pub(crate) trait AnyPage<U>: Send + Sync + 'static {
    /// The `TypeId` of the page's type, which its handlers find it by.
    fn page_type(&self) -> TypeId;

    fn as_any(&self) -> &dyn Any;

    fn slug(&self) -> &'static str;

    /// Its sidebar item, when it has one, before its group and visibility.
    fn navigation(&self) -> Option<Navigation>;

    /// The badge of its sidebar item for `user`, when the page has one.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;

    /// Whether `user` may open the page.
    fn can_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    /// Whether `user` may open the page, with the denial's message.
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    /// The actions in the page's header: the [`PageActions`] of the page's type.
    fn header_actions(&self) -> &dyn Any;

    /// The rules of the file field at `path` for which `user` uploads a file: one of the page's form,
    /// or with `action`, one of the modal of the action of that name in its header. The user must be
    /// allowed to open the page, to run the action and to change the field: a `403` otherwise, and a
    /// `404` for a path that names no file field.
    fn upload_rules<'a>(&'a self, user: &'a U, action: Option<&'a str>, path: &'a str) -> BoxFuture<'a, FileRules>;

    /// The related models of the page's relationship selects, by field, whose resources serve their
    /// options: a dashboard's filters'. A schema page has none.
    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        Vec::new()
    }

    /// Adds the page's routes to the panel's group of logged-in users.
    fn routes(&self, route: &mut Router);
}

/// What the sidebar shows of a page.
pub(crate) struct Navigation {
    pub label: &'static str,
    pub icon: Option<Icon>,
    pub group: Option<&'static (dyn HasLabel + Sync)>,
    pub sort: Option<i32>,
}

/// The page `P` with its form.
pub(crate) struct Registered<P: Page> {
    form: Form<P::Data>,
    actions: PageActions<P>,
}

impl<P: Page> Registered<P> {
    /// Builds the page's form.
    pub(crate) fn new() -> Self {
        let form = P::components(Form::new());
        let actions = P::header_actions(PageActions::new());
        Self { form, actions }
    }

    /// What keeps the page from booting, each naming the page `name`: its fields' conditions read one
    /// another in a cycle, or a field needs what only a resource has: a `unique` rule, which needs a
    /// table, or options that a resource's routes serve, as a relationship select or a select whose
    /// options follow another field.
    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if let Err(error) = self.form.check(&[]) {
            problems.push(format!("{name}'s form: {error}"));
        }
        problems.extend(live_fields_problem(&self.form, &format!("{name}'s form")));
        problems.extend(form_action::problems::<P::User>(
            &format!("{name}'s form"),
            &self.form.actions().collect::<Vec<_>>(),
        ));
        if !P::HAS_SUBMIT {
            problems.extend(form_action::form_actions_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        for field in self.form.fields() {
            let need = if field.is_unique() {
                "a `unique` rule needs a table"
            } else if field.relationship().is_some() {
                "a relationship select needs a resource of its records"
            } else if field.options_from().is_some() {
                "a select whose options follow another field needs a resource to serve them"
            } else {
                continue;
            };
            problems.push(format!(
                "{name} can't show `{}`: {need}, which a page hasn't",
                field.name()
            ));
        }
        problems
    }

    pub(crate) fn form(&self) -> &Form<P::Data> {
        &self.form
    }

    pub(crate) fn actions(&self) -> &PageActions<P> {
        &self.actions
    }

    /// The page's schema, with every field of its form.
    pub(crate) fn schema(&self) -> schema::Page {
        schema::Page {
            v: Version,
            slug: P::SLUG.into(),
            title: P::TITLE.into(),
            form: self.form.to_schema(),
            has_submit: P::HAS_SUBMIT,
            header_actions: self.actions.to_schema(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        }
    }

    /// The operation of the page's form: a page that submits edits the data that `mount` gave, or
    /// creates it from its fields' defaults, and one that doesn't shows it read-only.
    pub(crate) fn operation(mounted: bool) -> Operation {
        match (P::HAS_SUBMIT, mounted) {
            (false, _) => Operation::View,
            (true, true) => Operation::Edit,
            (true, false) => Operation::Create,
        }
    }

    /// Validates `user`'s `input` against the form, as a resource's save does, stores the uploads that
    /// its file fields submit, and decodes it into the page's data, with the files that the submit
    /// commits once it succeeds. `mounted` is the data that the form started from, whose values the
    /// fields that the user may not change keep, and whose paths its file fields may keep. A
    /// Precognition request stops once its fields are valid.
    pub(crate) async fn validate(
        &self,
        user: &P::User,
        input: Map<String, Value>,
        mounted: Option<Map<String, Value>>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let operation = Self::operation(mounted.is_some());
        let rules = laravel::validation::Rules::new();
        let unique = |_| -> laravel::validation::Rule { unreachable!("`Registered::new` rejects a unique field") };
        let validated = FormInput::validate(
            &self.form,
            operation,
            user,
            input,
            mounted.as_ref(),
            rules,
            &[],
            &[],
            unique,
        )
        .await?;
        Precognition::stop()?;
        let mut values = validated.into_values();
        let stored = mounted.clone().map(Value::Object);
        let files = store_files(
            &self.form,
            &UploadTarget::Page(P::SLUG.to_owned()),
            &mut values,
            stored.as_ref(),
        )
        .await?;
        for (name, value) in mounted.into_iter().flatten() {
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

impl<P: Page> AnyPage<P::User> for Registered<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &'static str {
        P::SLUG
    }

    fn navigation(&self) -> Option<Navigation> {
        P::SHOULD_REGISTER_NAVIGATION.then_some(Navigation {
            label: P::NAVIGATION_LABEL,
            icon: P::NAVIGATION_ICON,
            group: P::NAVIGATION_GROUP,
            sort: P::NAVIGATION_SORT,
        })
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>)
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(P::authorize(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(P::authorize(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            P::authorize(user).await?.authorize()?;
            if let Some(action) = action {
                return self.actions.upload_rules(user, action, path).await;
            }
            if !P::HAS_SUBMIT {
                return Err(laravel::abort(404));
            }
            let operation = Self::operation(P::mount(user).await?.is_some());
            let fields: Vec<_> = self.form.fields().collect();
            upload_rules(&fields, &self.form.access(user).await?, path, operation)
        })
    }

    fn routes(&self, route: &mut Router) {
        let path = format!("/{}", P::SLUG);
        route.get(&path, pages::show::<P>);
        if P::HAS_SUBMIT {
            route
                .patch(&path, pages::update::<P>)
                .middleware(HandlePrecognitiveRequests);
        }
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P>)
            .middleware(HandlePrecognitiveRequests);
        if P::HAS_SUBMIT {
            route.post(
                &format!("{path}/form-actions/{{action}}"),
                form_action_runs::pages::store::<P>,
            );
        }
    }
}
