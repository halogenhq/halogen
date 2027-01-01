//! Procedural macros for Halogen's Laravel Rust resources, pages, actions and typed inputs.
//!
//! Applications normally use the macros re-exported by `halogen`, such as `#[halogen::resource]`.
//! Direct imports from this crate use the same runtime traits.
//!
//! # Example
//!
//! Derive the labels shown for product statuses:
//!
//! ```
//! use halogen::HasLabel;
//!
//! #[derive(halogen_macros::HasLabel)]
//! enum ProductStatus {
//!     Draft,
//!     #[label("For sale")]
//!     Active,
//! }
//!
//! assert_eq!(ProductStatus::Active.label().text(), "For sale");
//! ```
//!
//! Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources)
//! for model, policy and builder declarations.

#![warn(missing_docs)]

mod ability;
mod access_token;
mod action;
mod activity_log;
mod args;
mod blocks;
mod cluster;
mod collaboration_draft;
mod columns;
mod conversation;
mod dashboard_layout;
mod database_notification;
mod discussion;
mod discussion_mute;
mod forget;
mod import;
mod input;
mod multi_factor_authentication;
mod oauth_store;
mod options;
mod page;
mod relation_manager;
mod resource;
mod row;
mod saved_view;
mod screen;
mod serde_names;
mod store;
mod widget;

use proc_macro::TokenStream;

/// Labels each variant of a unit-only enum: `#[derive(halogen::HasLabel)]` implements
/// `halogen::HasLabel` with the variant's `#[label("In review")]`, which
/// reads in each request's locale, or else its name in sentence case, as "In review" for `InReview`.
#[proc_macro_derive(HasLabel, attributes(label))]
pub fn has_label(item: TokenStream) -> TokenStream {
    options::expand_label(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Colors each variant of a unit-only enum: `#[derive(halogen::HasColor)]` implements
/// `halogen::HasColor` with the variant's `#[color(Success)]`, a `halogen::Color` variant, which
/// every variant has. With `HasOptions`, `Stage::colors()` lists them for a badge's, an icon's or a
/// toggle button's `colors(..)`.
#[proc_macro_derive(HasColor, attributes(color))]
pub fn has_color(item: TokenStream) -> TokenStream {
    options::expand_color(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Gives each variant of a unit-only enum an icon: `#[derive(halogen::HasIcon)]` implements
/// `halogen::HasIcon` with the variant's `#[icon(CircleCheck)]`, a `halogen::Icon` variant, which
/// every variant has. With `HasOptions`, `Stage::icons()` lists them for an icon column's, an icon
/// entry's or a toggle button's `icons(..)`.
#[proc_macro_derive(HasIcon, attributes(icon))]
pub fn has_icon(item: TokenStream) -> TokenStream {
    options::expand_icon(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Describes the variants of a unit-only enum: `#[derive(halogen::HasDescription)]` implements
/// `halogen::HasDescription` with the variant's `#[description(..)]`, if it has one. With
/// `HasOptions`, `Visibility::descriptions()` lists them for a radio's `descriptions(..)`.
#[proc_macro_derive(HasDescription, attributes(description))]
pub fn has_description(item: TokenStream) -> TokenStream {
    options::expand_description(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes each variant of a unit-only enum an option: `#[derive(halogen::HasOptions)]` implements
/// `halogen::HasOptions` with the variants in their order, which a select, a radio or a checkbox list
/// on a column of the enum offers with `enum_options()`. The enum also derives `HasLabel`, `Clone`,
/// `Serialize` and `Deserialize`, whose names the form sends and writes.
#[proc_macro_derive(HasOptions)]
pub fn has_options(item: TokenStream) -> TokenStream {
    options::expand_options(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Names the ability that a function decides, for a setter that takes one, such as a field's
/// `visible_for`: `ability!(PostPolicy::view_fee)` is the function `PostPolicy::view_fee` under the
/// name `PostPolicy::view_fee`, and `ability!(policies::view_reports)` is `policies::view_reports`.
/// The last two segments of the path are the owner and the method, without their generic arguments,
/// so `ability!(HealthPolicy::view::<User>)` is `HealthPolicy::view`. The panel lists the ability and
/// its `authorize_with` hooks answer it, while a function passed without `ability!` runs as written,
/// under no name.
#[proc_macro]
pub fn ability(input: TokenStream) -> TokenStream {
    ability::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Names an action on the wire: `#[derive(halogen::Action)] pub struct PublishSelected;` is the
/// action `publish-selected`, its type's name in the contract's kebab case, in which a run of capitals
/// is one word (`HTTPPing` and `HttpPing` are both `http-ping`). `#[action(id = "ping")]` declares
/// another ID, in kebab case. Implement `halogen::Action` for the type to say what it runs on
/// a record.
#[proc_macro_derive(Action, attributes(action))]
pub fn action(item: TokenStream) -> TokenStream {
    action::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Names a widget on the wire: `#[derive(halogen::widgets::Widget)] pub struct PostsOverview;` is the
/// widget `posts-overview`, which its page's `widget:posts-overview` prop carries: its type's name in
/// the contract's kebab case, or the `#[widget(name = "overview")]` it declares, in kebab case.
/// Implement `halogen::widgets::Widget` for the type to say what it shows.
#[proc_macro_derive(Widget, attributes(widget))]
pub fn widget(item: TokenStream) -> TokenStream {
    widget::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a struct with named fields the input of an action's modal, or an item of a repeater:
/// `#[derive(halogen::Input, Serialize, Deserialize)]`.
///
/// Each field gets a typed key, an associated constant of the field's name, which the fields of the
/// modal or of the repeater's item form take as their column: `TextInput::new(PublishInput::note)`
/// for the field `note`. The validated values decode into the struct with serde, after the values
/// of the types that a form writes, such as numbers and dates, are decoded as the resource's writes
/// decode them: a select's `"7"` is the number `7`. A value of a modal that doesn't decode is its
/// field's error. The derive also implements `halogen::form::FormValue`, so that a resource writes a
/// `Json<Vec<_>>` column of the struct through a `Repeater`.
#[proc_macro_derive(Input)]
pub fn input(item: TokenStream) -> TokenStream {
    input::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `halogen::table::Row` for a row of a table that a `TableSource` fills, such as the crawl
/// errors that an API reports, rather than a model's query.
///
/// Each field gets a typed key, an associated constant of the field's name, which the table's columns
/// and filters take as their column: `TextColumn::new(CrawlError::url)` for the field `url`. The field
/// marked `#[row(key)]` tells the rows apart, and every sort of the table ends with it, so that rows
/// whose sorted values tie keep one order from page to page.
#[proc_macro_derive(Row, attributes(row))]
pub fn row(item: TokenStream) -> TokenStream {
    row::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes an enum the blocks of a builder: `#[derive(halogen::Blocks, Serialize, Deserialize)]` with
/// `#[serde(tag = "type", content = "data")]`, whose variants each hold a struct that derives
/// `halogen::Input`, as `Heading(HeadingBlock)`.
///
/// Each variant gets a typed block, an associated constant of its name in snake case, which a
/// builder's `block` takes: `Builder::new(Page::content).block(ContentBlock::heading, |block| ..)`
/// for the variant `Heading`. Its type is the variant's tag, as the enum's `rename_all` and the
/// variant's `rename` name it, and its label the variant's `#[label("..")]`, or else its name in
/// sentence case. The derive implements `halogen::form::FormValue`, which decodes a block through its
/// struct's, so that a resource writes a `Json<Vec<_>>` column of the enum through a `Builder`.
#[proc_macro_derive(Blocks, attributes(label))]
pub fn blocks(item: TokenStream) -> TokenStream {
    blocks::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Declares a panel resource on its `impl halogen::ResourceHooks`: over a `#[model]`, or with
/// `store = ..` in place of `model`, over a `halogen::store::RecordStore` on its `impl halogen::StoreHooks`.
///
/// ```ignore
/// #[halogen::resource(model = Post, policy = PostPolicy)]
/// impl halogen::ResourceHooks for PostResource {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components((TextInput::new(Post::title).required(), Toggle::new(Post::published)))
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns([TextColumn::new(Post::title).searchable().sortable()])
///     }
///
///     async fn before_save(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
///         laravel::abort_if(post.published, 409)
///     }
/// }
/// ```
///
/// A resource without pages takes `representation = ..` and `input = ..` in place of a form and a table. No form field
/// checks the key of a related record in its input, so give that column an `exists` rule in `rules`, within the panel's
/// tenant.
///
/// Read [Resources](https://halogenhq.dev/rust/docs/0.x/reference/resource-methods) for the arguments and the
/// hooks, and [Record stores](https://halogenhq.dev/rust/docs/0.x/resources/custom-data-sources) for a
/// resource over a store.
#[proc_macro_attribute]
pub fn resource(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    resource::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// Declares a page of the panel on its `impl halogen::Page`, or a page of a resource's record on its
/// `impl halogen::RecordPage`.
///
/// ```ignore
/// #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl halogen::Page for ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
///         Ok(Some(Profile { name: user.name.clone(), email: user.email.clone() }))
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
/// ```
///
/// Read [Schema pages](https://halogenhq.dev/rust/docs/0.x/panels/custom-pages#schema-pages) for the arguments and
/// the hooks.
#[proc_macro_attribute]
pub fn page(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    page::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// Makes a unit struct a cluster of the panel: resources and pages that share one item of the
/// navigation, a URL prefix, a breadcrumb and a sub-navigation.
///
/// ```ignore
/// #[derive(halogen::Cluster)]
/// #[cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
/// pub struct WebsiteCluster;
///
/// #[halogen::page(policy = AdminPolicy::view_settings, cluster = WebsiteCluster)]
/// impl halogen::Page for SettingsPage { /* .. */ }
/// ```
///
/// The derive implements `halogen::Cluster` for the struct. A resource joins it with
/// `#[halogen::resource(cluster = WebsiteCluster)]`, a schema page with
/// `#[halogen::page(cluster = WebsiteCluster)]`, and a custom page or a dashboard with its
/// `PanelPage::CLUSTER`; the panel adds the cluster with its first member.
///
/// `#[cluster(..)]` takes:
///
/// - `slug`, derived from the type's name without `Cluster` (`website`) unless given;
/// - `title`, derived from the name ("Website") unless given, and
///   `navigation_label` and `breadcrumb`, the title unless given;
/// - `navigation_icon`, an `Icon`, `navigation_group`, a value of the panel's type of groups such as
///   `Desk::Administration`, and `navigation_sort`, of the cluster's item in the navigation.
#[proc_macro_derive(Cluster, attributes(cluster))]
pub fn cluster(item: TokenStream) -> TokenStream {
    cluster::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Declares a relation manager, the table of an owner record's related records under its edit and
/// View pages, on its `impl halogen::RelationManagerHooks`.
///
/// ```ignore
/// #[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]
/// impl halogen::RelationManagerHooks for PostsRelationManager {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components([TextInput::new(Post::title).required()])
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns([TextColumn::new(Post::title).searchable()])
///     }
/// }
/// ```
///
/// Read [Relation managers](https://halogenhq.dev/rust/docs/0.x/resources/managing-relationships) for the
/// arguments and the hooks.
#[proc_macro_attribute]
pub fn relation_manager(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    relation_manager::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

// The block's functions stay in an inherent `impl`, so that their bodies are still checked and the error is the only
// one, not one for each item that the trait's `impl` would miss.
fn rejected(error: syn::Error, item: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let error = error.into_compile_error();
    let Ok(mut block) = syn::parse2::<syn::ItemImpl>(item) else {
        return error;
    };
    let Some((name, user)) = resource::implemented_type(&block) else {
        return error;
    };
    let declared = resource::generics::unit_struct(name, user.as_ref());
    block.trait_ = None;
    block.items.retain(|item| matches!(item, syn::ImplItem::Fn(_)));
    quote::quote! {
        #error

        #declared

        #[allow(dead_code)]
        #block
    }
}

/// Implements `halogen::store::DatabaseNotificationStore` on the `#[model]` of the users' database
/// notifications, which `halogen:install --notifications` writes with its migration, with typed
/// queries that each filter by the user's key, so that one of another user's notifications is a
/// `404`. It also makes the user receive `halogen::Database`, whose notifications the user's key
/// routes:
///
/// ```ignore
/// #[model(table = "notifications")]
/// #[derive(halogen::DatabaseNotificationStore)]
/// #[database_notification(user = User)]
/// pub struct DatabaseNotification {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub data: Json<halogen::schema::Notification>,
///     pub read_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
/// ```
///
/// `user` is the panel's user model, `crate::models::User` by default.
///
/// It also writes the queued actions' job, batch callback and last job, `DatabaseNotificationQueuedRun`,
/// `DatabaseNotificationQueuedRunFinished` and `DatabaseNotificationQueuedRunFinish` for this model,
/// which carry the user and tell them how the run went. The queue knows them by this model's name and
/// by `user` as you write it. If two modules each have such a model of the same name, write the whole
/// path of each user, as in `user = crate::customers::User`. Read
/// [Database notifications](https://halogenhq.dev/rust/docs/0.x/panels/notifications#database).
#[proc_macro_derive(DatabaseNotificationStore, attributes(database_notification))]
pub fn database_notification_store(item: TokenStream) -> TokenStream {
    database_notification::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::ActivityLogStore` on the `#[model]` of the panel's activity log, which
/// `halogen:install --activity-log` writes with its migration, with typed queries of a panel's
/// entries, newest first, that load each entry's user: `#[derive(halogen::ActivityLogStore)]` with
/// `#[activity_log(user = User)]`, after `#[model(table = "activity_log")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default. Read
/// [Activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log).
#[proc_macro_derive(ActivityLogStore, attributes(activity_log))]
pub fn activity_log_store(item: TokenStream) -> TokenStream {
    activity_log::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::DiscussionStore` on the `#[model]` of the panel's discussions, which
/// `halogen:install --discussions` writes with its migration, with typed queries of a context's
/// messages that load their authors, and makes the user receive `halogen::DiscussionChannel`:
/// `#[derive(halogen::DiscussionStore)]` with `#[discussion(user = User, search = [User::name])]`,
/// after `#[model(table = "halogen_discussion_messages")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default, and `search` the user's
/// columns that the mention picker searches, `[User::name]` by default. Read
/// [Discussions](https://halogenhq.dev/rust/docs/0.x/panels/collaboration#discussions).
#[proc_macro_derive(DiscussionStore, attributes(discussion))]
pub fn discussion_store(item: TokenStream) -> TokenStream {
    discussion::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::DiscussionMuteStore` on the `#[model]` of the threads that users muted
/// and of the users who get no email of the discussions, which `halogen:install --discussions` writes with
/// its migration: `#[derive(halogen::DiscussionMuteStore)]` with `#[discussion_mute(user = User)]`, after
/// `#[model(table = "halogen_discussion_mutes")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default. Read
/// [Discussions](https://halogenhq.dev/rust/docs/0.x/panels/collaboration#discussions).
#[proc_macro_derive(DiscussionMuteStore, attributes(discussion_mute))]
pub fn discussion_mute_store(item: TokenStream) -> TokenStream {
    discussion_mute::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::CollaborationDraftStore` on the `#[model]` of the collaborative
/// fields' drafts, which `halogen:install --collaboration` writes with its migration: one draft per
/// document, whose state a write replaces only at the version it read, so that no update is lost.
/// `#[derive(halogen::CollaborationDraftStore)]` goes after
/// `#[model(table = "halogen_collaboration_drafts")]` and takes no attribute. Read
/// [Collaborative editing](https://halogenhq.dev/rust/docs/0.x/panels/collaboration#collaborative-editing).
#[proc_macro_derive(CollaborationDraftStore)]
pub fn collaboration_draft_store(item: TokenStream) -> TokenStream {
    collaboration_draft::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::ConversationStore` on the `#[model]` of the users' conversations with
/// the assistant, which `halogen:install --assistant` writes with its messages' model and their
/// migration. Every query of a conversation filters by the user's key and the panel, and each write of
/// a run is conditional, so that one run goes at a time and a stop or an approval counts once:
/// `#[derive(halogen::ConversationStore)]` with `#[conversation(user = User, messages = ConversationMessage)]`,
/// after `#[model(table = "halogen_conversations")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default, and `messages` the messages'
/// model, `crate::models::ConversationMessage` by default. Read
/// [The assistant](https://halogenhq.dev/rust/docs/0.x/ai-and-api/assistant).
#[proc_macro_derive(ConversationStore, attributes(conversation))]
pub fn conversation_store(item: TokenStream) -> TokenStream {
    conversation::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::SavedViewStore` on the `#[model]` of the users' saved views of the
/// lists, which `halogen:install --saved-views` writes with its migration, with typed queries of one
/// list that each filter by the user's key, or by the view's sharing for the views a user may apply:
/// `#[derive(halogen::SavedViewStore)]` with `#[saved_view(user = User)]`, after
/// `#[model(table = "saved_views")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default. Read
/// [Saved views](https://halogenhq.dev/rust/docs/0.x/tables/tabs-and-saved-views).
#[proc_macro_derive(SavedViewStore, attributes(saved_view))]
pub fn saved_view_store(item: TokenStream) -> TokenStream {
    saved_view::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::DashboardLayoutStore` on the `#[model]` of the users' layouts of the
/// dashboards, which `halogen:install --dashboard-layouts` writes with its migration, with typed
/// queries of one dashboard that each filter by the user's key:
/// `#[derive(halogen::DashboardLayoutStore)]` with `#[dashboard_layout(user = User)]`, after
/// `#[model(table = "dashboard_layouts")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default. Read
/// [Dashboards](https://halogenhq.dev/rust/docs/0.x/widgets/dashboards).
#[proc_macro_derive(DashboardLayoutStore, attributes(dashboard_layout))]
pub fn dashboard_layout_store(item: TokenStream) -> TokenStream {
    dashboard_layout::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::ScreenStore` on the `#[model]` of the screens that the users saved,
/// which `halogen:install --assistant` writes with its migration, with typed queries of one place
/// that each filter by the user's key, or by the screen's sharing for those a user may open:
/// `#[derive(halogen::ScreenStore)]` with `#[screen(user = User)]`, after
/// `#[model(table = "halogen_screens")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default.
#[proc_macro_derive(ScreenStore, attributes(screen))]
pub fn screen_store(item: TokenStream) -> TokenStream {
    screen::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::AccessTokenStore` on the `#[model]` of the users' personal access
/// tokens, which `halogen:install --ai` writes with its migration, with typed queries that filter a
/// user's tokens by the user's key and load a token by its key, with its user, for the guard:
/// `#[derive(halogen::AccessTokenStore)]` with `#[access_token(user = User)]`, after
/// `#[model(table = "halogen_access_tokens")]`.
///
/// `user` is the panel's user model, `crate::models::User` by default. Read
/// [Access](https://halogenhq.dev/rust/docs/0.x/ai-and-api/access-tokens).
#[proc_macro_derive(AccessTokenStore, attributes(access_token))]
pub fn access_token_store(item: TokenStream) -> TokenStream {
    access_token::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::store::OauthStore` and `halogen::store::EnterpriseIdentityStore` on the
/// `#[model]` of the clients of a panel's OAuth 2.1 authorization server, over it and the models of
/// the users' consents, the authorization codes, the tokens and the identity provider's users linked
/// to the panel's, which `halogen:install --ai` writes with their migration:
/// `#[derive(halogen::OauthStore)]` with `#[oauth(user = User)]`, after
/// `#[model(table = "halogen_oauth_clients")]`. A user found by a verified email address needs an
/// `email` column and `MustVerifyEmail`.
///
/// `user` is the panel's user model, `crate::models::User` by default, and `consents`, `codes`,
/// `tokens` and `identities` the models of the other tables, `crate::models::OauthConsent`,
/// `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` by default. Read
/// [OAuth](https://halogenhq.dev/rust/docs/0.x/ai-and-api/oauth).
#[proc_macro_derive(OauthStore, attributes(oauth))]
pub fn oauth_store(item: TokenStream) -> TokenStream {
    oauth_store::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::accounts::HasAppAuthentication` on a `#[model]` user, whose authenticator app
/// a panel's app authentication checks codes against. The model needs
/// `app_authentication_secret: Option<Encrypted<String>>` and `app_authentication_last_step:
/// Option<i64>`, both `#[serde(skip)]`, and an `email`, which names the account in the app.
#[proc_macro_derive(HasAppAuthentication)]
pub fn has_app_authentication(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_app)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::accounts::HasAppAuthenticationRecovery` on a `#[model]` user, whose recovery
/// codes stand in for the authenticator app once each. The model needs
/// `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasAppAuthenticationRecovery)]
pub fn has_app_authentication_recovery(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_recovery)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::accounts::HasEmailAuthentication` on a `#[model]` user, who receives codes by
/// email. The model needs `has_email_authentication: bool`.
#[proc_macro_derive(HasEmailAuthentication)]
pub fn has_email_authentication(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_email)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::accounts::HasPasskeys` on a `#[model]` user, who passes the second factor with
/// a passkey. The model needs `passkeys: Option<Json<Vec<halogen::accounts::Passkey>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasPasskeys)]
pub fn has_passkeys(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_passkeys)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
