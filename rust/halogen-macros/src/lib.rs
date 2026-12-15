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
//! assert_eq!(ProductStatus::Active.label(), "For sale");
//! ```
//!
//! Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources)
//! for model, policy and builder declarations.

#![warn(missing_docs)]

mod access_token;
mod action;
mod activity_log;
mod args;
mod blocks;
mod catalog;
mod cluster;
mod collaboration_draft;
mod columns;
mod database_notification;
mod discussion;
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
mod store;
mod widget;

use proc_macro::TokenStream;

/// Labels each variant of a unit-only enum: `#[derive(halogen::HasLabel)]` implements
/// `halogen::HasLabel` with the variant's `#[label("In review")]`, or the message of its
/// `#[label(Portal::InReview)]`, a key of a `halogen::i18n::Catalog`, in the request's locale, or else
/// its name in sentence case, as "In review" for `InReview`.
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
/// `halogen::HasDescription` with the variant's `#[description("..")]`, if it has one. With
/// `HasOptions`, `Visibility::descriptions()` lists them for a radio's `descriptions(..)`.
#[proc_macro_derive(HasDescription, attributes(description))]
pub fn has_description(item: TokenStream) -> TokenStream {
    options::expand_description(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes each variant of a unit-only enum a key of the application's messages:
/// `#[derive(halogen::i18n::Catalog)]` implements `halogen::i18n::Catalog` with the messages of each
/// locale that `#[catalog(en = include_str!("../lang/forge/en.json"), vi = ..)]` names, and
/// `Display` with the key's message in the request's locale. A variant's key is its
/// `#[key("meetups.this_week")]`, or else its name in snake case, as `starts_at` for `StartsAt`.
#[proc_macro_derive(Catalog, attributes(catalog, key))]
pub fn catalog(item: TokenStream) -> TokenStream {
    catalog::expand(item.into())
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

/// Names an action on the wire: `#[derive(halogen::Action)] pub struct PublishSelected;` is the
/// action `publish-selected`, its type's name in the contract's kebab case, in which a run of capitals
/// is one word (`HTTPPing` and `HttpPing` are both `http-ping`). `#[action(id = "ping")]` declares
/// another ID, in kebab case. Implement `halogen::Action<R>` for the type to make it an action of the
/// resource `R`.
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
///         table.columns((TextColumn::new(Post::title).searchable().sortable(),))
///     }
///
///     async fn before_save(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
///         laravel::abort_if(post.published, 409)
///     }
/// }
/// ```
///
/// Read [Resources](https://halogenhq.dev/rust/docs/0.x/resources/definition) for the arguments and the
/// hooks, and [Record stores](https://halogenhq.dev/rust/docs/0.x/resources/record-stores) for a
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
/// Read [Schema pages](https://halogenhq.dev/rust/docs/0.x/pages/schema-pages) for the arguments and
/// the hooks.
#[proc_macro_attribute]
pub fn page(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    page::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// Turns a unit struct into a cluster of the panel: resources and pages that share one item of the
/// navigation, a URL prefix, a breadcrumb and a sub-navigation.
///
/// ```ignore
/// #[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
/// pub struct WebsiteCluster;
///
/// #[halogen::page(policy = AdminPolicy::view_settings, cluster = WebsiteCluster)]
/// impl halogen::Page for SettingsPage { /* .. */ }
/// ```
///
/// The macro implements `halogen::Cluster` for the struct. A resource joins it with
/// `#[halogen::resource(cluster = WebsiteCluster)]` and a schema page with
/// `#[halogen::page(cluster = WebsiteCluster)]`, and the panel adds the cluster with its first member.
///
/// Arguments:
///
/// - `slug` and `title`, derived from the type's name without `Cluster` (`website`, "Website") unless
///   given, and `navigation_label` and `breadcrumb`, the title unless given.
/// - `navigation_icon`, an `Icon`, `navigation_group`, a value of the panel's type of groups such as
///   `Desk::Administration`, and `navigation_sort`, of the cluster's item in the navigation.
#[proc_macro_attribute]
pub fn cluster(args: TokenStream, item: TokenStream) -> TokenStream {
    cluster::expand(args.into(), item.into())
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
///         form.components((TextInput::new(Post::title).required(),))
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns((TextColumn::new(Post::title).searchable(),))
///     }
/// }
/// ```
///
/// Read [Relation managers](https://halogenhq.dev/rust/docs/0.x/resources/relation-managers) for the
/// arguments and the hooks.
#[proc_macro_attribute]
pub fn relation_manager(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    relation_manager::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// What a macro on an `impl` block expands to when it rejects the block: the error, beside the type
/// that the block implements and the block's functions in an inherent `impl` of it, so that their
/// imports resolve, their bodies are still checked, and the error is the only one, rather than one
/// for each item that the trait's `impl` would miss. A block that names no plain type is the error
/// alone.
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
    // The marks of a resource's marked methods are for the macro alone.
    block.items.retain(|item| matches!(item, syn::ImplItem::Fn(_)));
    for item in &mut block.items {
        if let syn::ImplItem::Fn(function) = item {
            function.attrs.retain(|attr| {
                !["filter", "search", "sort", "tab", "ternary"]
                    .iter()
                    .any(|mark| attr.path().is_ident(mark))
            });
        }
    }
    quote::quote! {
        #error

        #declared

        #[allow(dead_code)]
        #block
    }
}

/// Makes a `#[model]` the table of the users' database notifications, which `halogen:install
/// --notifications` writes with its migration:
///
/// ```ignore
/// #[model(table = "notifications")]
/// #[halogen::database_notification(user = User)]
/// pub struct DatabaseNotification {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub data: Json<halogen::schema::Notification>,
///     pub read_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
/// ```
///
/// The macro implements `halogen::DatabaseNotificationStore<User>` for the model, with typed queries
/// that each filter by the user's key, so that one of another user's notifications is a `404`. It
/// also implements `Receives<halogen::Database>` for `User`, whose key is where the channel stores
/// a notification, so `Notification::new("Export ready").send_to_database(&user)` compiles.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn database_notification(args: TokenStream, item: TokenStream) -> TokenStream {
    database_notification::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the panel's activity log, which `halogen:install --activity-log`
/// writes with its migration:
///
/// ```ignore
/// #[model(table = "activity_log")]
/// #[halogen::activity_log(user = User)]
/// pub struct ActivityEntry {
///     pub id: Ulid,
///     pub user_id: Option<i64>,
///     pub panel: String,
///     pub resource: Option<String>,
///     pub record_key: Option<String>,
///     pub event: String,
///     pub batch: Option<String>,
///     pub tenant: Option<String>,
///     pub origin: Option<Json<halogen::events::Origin>>,
///     pub changes: Json<Vec<halogen::events::FieldChange>>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).activity_log::<ActivityEntry>()
/// ```
///
/// The macro implements `halogen::activity_log::ActivityLogStore<User>` for the model, with typed
/// queries of a panel's entries, newest first, that load each entry's user.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn activity_log(args: TokenStream, item: TokenStream) -> TokenStream {
    activity_log::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the panel's discussions, which `halogen:install --discussions`
/// writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_discussion_messages")]
/// #[halogen::discussion(user = User, search = [User::name, User::email])]
/// pub struct DiscussionMessage {
///     pub id: Ulid,
///     pub user_id: Option<i64>,
///     pub panel: String,
///     pub context_type: String,
///     pub context_key: String,
///     pub parent_id: Option<Ulid>,
///     pub body: String,
///     pub mentions: Json<Vec<serde_json::Value>>,
///     pub edited_at: Option<Timestamp>,
///     pub deleted_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel)
///     .database_notifications::<DatabaseNotification>()
///     .discussions::<DiscussionMessage>()
/// ```
///
/// The macro implements `halogen::DiscussionStore<User>` for the model, with typed queries of a
/// context's messages that load their authors, and makes `User` receive
/// `halogen::DiscussionChannel`, which delivers the discussions' notifications.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `search`: the user's columns that the mention picker searches, `[User::name]` by default.
#[proc_macro_attribute]
pub fn discussion(args: TokenStream, item: TokenStream) -> TokenStream {
    discussion::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the collaborative fields' drafts, which `halogen:install
/// --collaboration` writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_collaboration_drafts")]
/// #[halogen::collaboration_draft]
/// pub struct CollaborationDraft {
///     pub id: Ulid,
///     pub panel: String,
///     pub resource: String,
///     pub record_key: String,
///     pub field: String,
///     pub state: Vec<u8>,
///     pub version: i64,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).collaboration_drafts::<CollaborationDraft>()
/// ```
///
/// The macro implements `halogen::collaboration::CollaborationDraftStore` for the model: one draft
/// per document, a field of a record of a resource of a panel, whose state a write replaces only at
/// the version it read, so that no update is lost.
#[proc_macro_attribute]
pub fn collaboration_draft(args: TokenStream, item: TokenStream) -> TokenStream {
    collaboration_draft::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the users' saved views of the lists, which `halogen:install
/// --saved-views` writes with its migration:
///
/// ```ignore
/// #[model(table = "saved_views")]
/// #[halogen::saved_view(user = User)]
/// pub struct SavedView {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub panel: String,
///     pub resource: String,
///     pub name: String,
///     pub state: Json<halogen::schema::props::TableState>,
///     pub shared: bool,
///     pub is_default: bool,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
/// ```
///
/// The macro implements `halogen::SavedViewStore<User>` for the model, with typed queries of one
/// list that each filter by the user's key, or by the view's sharing for the views a user may
/// apply, so that a change to another user's view is a `404`.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn saved_view(args: TokenStream, item: TokenStream) -> TokenStream {
    saved_view::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the users' personal access tokens, with which AI clients act as
/// them, which `halogen:install --ai` writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_access_tokens")]
/// #[halogen::access_token(user = User)]
/// pub struct AccessToken {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub name: String,
///     #[serde(skip)]
///     pub token_hash: String,
///     pub scopes: Json<halogen::ai::Grant>,
///     pub expires_at: Timestamp,
///     pub last_used_at: Option<Timestamp>,
///     pub revoked_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).access_tokens::<AccessToken>()
/// ```
///
/// The macro implements `halogen::ai::AccessTokenStore<User>` for the model, with typed queries that
/// each filter a user's tokens by the user's key, so that revoking another user's token is a `404`,
/// and that load a token by its key, with its user, for the guard.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn access_token(args: TokenStream, item: TokenStream) -> TokenStream {
    access_token::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the clients of a panel's OAuth 2.1 authorization server, and
/// implements the server's store over it and the models of the users' consents, the authorization
/// codes, the tokens and the identity provider's users linked to the panel's, which
/// `halogen:install --ai` writes with their migration:
///
/// ```ignore
/// #[model(table = "halogen_oauth_clients")]
/// #[halogen::oauth_store(user = User)]
/// pub struct OauthClient {
///     pub id: Ulid,
///     pub client_id: String,
///     pub name: String,
///     pub client_uri: Option<String>,
///     pub logo_uri: Option<String>,
///     pub redirect_uris: Json<Vec<String>>,
///     pub is_registered: bool,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel)
///     .mcp(Mcp::new().oauth())
///     .oauth_store::<OauthClient>()
/// ```
///
/// The macro implements `halogen::ai::oauth::OauthStore<User>` for the model, with typed queries
/// that filter a user's consents by the user's key and find a code or a token by its SHA-256 alone,
/// and that rotate a refresh token in one transaction on the tokens model's connection, and
/// `halogen::ai::oauth::enterprise::EnterpriseIdentityStore<User>`, which finds the user of an
/// identity provider's subject by its link, or the first time by a verified email address: the user
/// model needs an `email` column and `MustVerifyEmail`.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `consents`, `codes`, `tokens` and `identities`: the models of the other tables,
///   `crate::models::OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` by
///   default.
#[proc_macro_attribute]
pub fn oauth_store(args: TokenStream, item: TokenStream) -> TokenStream {
    oauth_store::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasAppAuthentication` on a `#[model]` user, whose authenticator app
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

/// Implements `halogen::auth::HasAppAuthenticationRecovery` on a `#[model]` user, whose recovery
/// codes stand in for the authenticator app once each. The model needs
/// `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasAppAuthenticationRecovery)]
pub fn has_app_authentication_recovery(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_recovery)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasEmailAuthentication` on a `#[model]` user, who receives codes by
/// email. The model needs `has_email_authentication: bool`.
#[proc_macro_derive(HasEmailAuthentication)]
pub fn has_email_authentication(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_email)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasPasskeys` on a `#[model]` user, who passes the second factor with
/// a passkey. The model needs `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasPasskeys)]
pub fn has_passkeys(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_passkeys)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
