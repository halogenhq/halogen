//! The models and migrations of the tables that the panel's optional features keep, each with the
//! users' key type in its `user_id`.

use syn::{Fields, Item, Type};

use super::USER_MODEL;

/// The type of the users' key, which the notifications' and the saved views' `user_id` holds, and the
/// column it takes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct UserKey {
    pub(super) ty: &'static str,
    pub(super) column: &'static str,
}

impl UserKey {
    pub(super) const INTEGER: Self = Self {
        ty: "i64",
        column: "foreign_id",
    };

    /// The key of the `User` struct in `source`: its `id` field, when its type is one that a model key
    /// may have.
    pub(super) fn of(source: &str) -> Result<Self, String> {
        let file = syn::parse_file(source).map_err(|error| format!("Can't parse {USER_MODEL}: {error}"))?;
        let id = file
            .items
            .iter()
            .find_map(|item| match item {
                Item::Struct(user) if user.ident == "User" => match &user.fields {
                    Fields::Named(fields) => fields
                        .named
                        .iter()
                        .find(|field| field.ident.as_ref().is_some_and(|i| i == "id")),
                    _ => None,
                },
                _ => None,
            })
            .ok_or_else(|| format!("{USER_MODEL} has no `User` with an `id`"))?;
        let name = match &id.ty {
            Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
            _ => None,
        }
        .unwrap_or_default();
        let (ty, column) = match name.as_str() {
            "i16" => ("i16", "foreign_id"),
            "i32" => ("i32", "foreign_id"),
            "i64" => ("i64", "foreign_id"),
            "u16" => ("u16", "foreign_id"),
            "u32" => ("u32", "foreign_id"),
            "u64" => ("u64", "foreign_id"),
            "Uuid" => ("Uuid", "foreign_uuid"),
            "Ulid" => ("Ulid", "foreign_ulid"),
            "String" => ("String", "string"),
            _ => {
                return Err(format!(
                    "Can't tell the column of `User::id` in {USER_MODEL}: write the notifications' model and \
                     migration by hand"
                ));
            }
        };
        Ok(Self { ty, column })
    }
}

/// The model of the users' database notifications.
pub(super) fn notification_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::schema::Notification;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A notification that a user keeps in the panel's notifications, which `halogen::Database` stores.
#[model(table = \"notifications\")]
#[derive(halogen::DatabaseNotificationStore)]
#[database_notification(user = User)]
pub struct DatabaseNotification {{
    pub id: Ulid,
    pub user_id: {ty},
    pub data: Json<Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' database notifications, whose rows go with their user.
pub(super) fn notifications_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"notifications\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.json(\"data\");
            table.timestamp(\"read_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"user_id\", \"created_at\", \"id\"]);
            table.index([\"user_id\", \"read_at\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the collaborative fields' drafts.
pub(super) const COLLABORATION_MODEL_STUB: &str = "use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// The draft of a collaborative field of a record, which its open forms write together until one saves.
#[model(table = \"halogen_collaboration_drafts\")]
#[derive(halogen::CollaborationDraftStore)]
pub struct CollaborationDraft {
    pub id: Ulid,
    pub panel: String,
    pub resource: String,
    pub record_key: String,
    pub field: String,
    pub state: Vec<u8>,
    pub version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
";

/// The migration of the tables of the durable workflows that run the imports, as laravel-rust's
/// `database` workflow store keeps them.
pub(super) const WORKFLOW_MIGRATION_STUB: &str = "laravel::workflow::tables!();
";

/// The migration of the rows that each running import has written, which a chunk that runs again
/// skips.
pub(super) const IMPORTED_ROWS_MIGRATION_STUB: &str = "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create(\"imported_rows\", |table| {
            table.string(\"import_id\").length(26);
            table.big_integer(\"line\");

            table.primary([\"import_id\", \"line\"]);
        })
        .await
}
";

/// The migration of the collaborative fields' drafts, one per field of a record.
pub(super) const COLLABORATION_MIGRATION_STUB: &str = "use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create(\"halogen_collaboration_drafts\", |table| {
            table.ulid(\"id\").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string(\"panel\").length(64);
            table.string(\"resource\").length(128);
            table.string(\"record_key\");
            table.string(\"field\");
            table.binary(\"state\");
            table.big_integer(\"version\");
            table.timestamps();

            table
                .unique([\"panel\", \"resource\", \"record_key\", \"field\"])
                .name(\"halogen_collaboration_drafts_record_field_unique\");
            table.index([\"panel\", \"updated_at\"]);
        })
        .await?;

    // A binary column is a blob on MySQL and MariaDB, which holds 64 KB, and a long article's state with its history
    // outgrows it.
    if matches!(tx.driver(), Driver::MySql | Driver::MariaDb) {
        tx.query(\"ALTER TABLE halogen_collaboration_drafts MODIFY state longblob NOT NULL\")
            .statement()
            .await?;
    }
    Ok(())
}
";

/// The model of the users' personal access tokens, whose hash its JSON leaves out.
pub(super) fn access_token_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A personal access token, with which an AI client acts as its user, within the token's grant.
#[model(table = \"halogen_access_tokens\")]
#[derive(halogen::AccessTokenStore)]
#[access_token(user = User)]
pub struct AccessToken {{
    pub id: Ulid,
    pub user_id: {ty},
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' personal access tokens, whose rows go with their user. The guard
/// finds a token by its key, and the account page lists a user's newest first.
pub(super) fn access_tokens_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_access_tokens\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"name\");
            table.string(\"token_hash\").length(64);
            table.json(\"scopes\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"last_used_at\").nullable();
            table.timestamp(\"revoked_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"token_hash\"]);
            table.index([\"user_id\", \"created_at\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The models of the panel's OAuth server, by their module and name: the clients, which carry the
/// store, the users' consents, the authorization codes and the tokens, whose hashes their JSON leaves
/// out, and the identity provider's users linked to the panel's.
pub(super) fn oauth_models(key: &UserKey) -> [(&'static str, &'static str, String); 5] {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    let ty = key.ty;
    [
        (
            "oauth_client",
            "OauthClient",
            "use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A client of the panel's OAuth server, known by its metadata document or registered, which holds
/// the server's store.
#[model(table = \"halogen_oauth_clients\")]
#[derive(halogen::OauthStore)]
#[oauth(user = User)]
pub struct OauthClient {
    pub id: Ulid,
    pub client_id: String,
    pub name: String,
    pub client_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub redirect_uris: Json<Vec<String>>,
    pub is_registered: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
"
            .to_owned(),
        ),
        (
            "oauth_consent",
            "OauthConsent",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// What a user, or their organization's identity provider, lets an OAuth client do as them.
#[model(table = \"halogen_oauth_consents\")]
pub struct OauthConsent {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    pub scopes: Json<Grant>,
    pub issuer: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_authorization_code",
            "OauthAuthorizationCode",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// An authorization code, which its client exchanges once for tokens.
#[model(table = \"halogen_oauth_authorization_codes\")]
pub struct OauthAuthorizationCode {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub code_hash: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_token",
            "OauthToken",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// An OAuth access token and its refresh token, with which a client acts as its user.
#[model(table = \"halogen_oauth_tokens\")]
pub struct OauthToken {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub token_hash: String,
    #[serde(skip)]
    pub refresh_token_hash: Option<String>,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub refresh_expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_identity",
            "OauthIdentity",
            format!(
                "use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// A user of an organization's identity provider, by its issuer, tenant and subject, linked to the
/// panel's user whom its grants act as.
#[model(table = \"halogen_oauth_identities\")]
pub struct OauthIdentity {{
    pub id: Ulid,
    pub user_id: {ty},
    pub issuer: String,
    pub tenant: Option<String>,
    pub subject: String,
    pub created_at: Timestamp,
}}
"
            ),
        ),
    ]
}

/// The migration of the OAuth server's tables. A client's consents, codes and tokens go with it, and
/// a user's with the user, their identity provider's links included. The server finds a code or a
/// token by its hash, a user's consent to a client is one row, and so is an identity's link.
pub(super) fn oauth_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_oauth_clients\", |table| {{
            table.ulid(\"id\").primary();
            table.string(\"client_id\").unique();
            table.string(\"name\");
            table.text(\"client_uri\").nullable();
            table.text(\"logo_uri\").nullable();
            table.json(\"redirect_uris\");
            table.boolean(\"is_registered\");
            table.timestamps();
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_consents\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.json(\"scopes\");
            table.string(\"issuer\").nullable();
            table.timestamps();

            table.unique([\"user_id\", \"oauth_client_id\"]);
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_authorization_codes\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.string(\"code_hash\").length(64).unique();
            table.text(\"redirect_uri\");
            table.string(\"code_challenge\").length(128);
            table.json(\"scopes\");
            table.string(\"resource\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"created_at\");
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_tokens\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.string(\"token_hash\").length(64).unique();
            table.string(\"refresh_token_hash\").length(64).nullable().unique();
            table.json(\"scopes\");
            table.string(\"resource\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"refresh_expires_at\").nullable();
            table.timestamp(\"revoked_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"user_id\", \"oauth_client_id\"]);
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_identities\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"issuer\");
            table.string(\"tenant\").nullable();
            table.string(\"subject\");
            table.timestamp(\"created_at\");

            table.unique([\"issuer\", \"tenant\", \"subject\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the users' saved views.
pub(super) fn saved_view_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A list's state that a user keeps under a name, which the list's Views menu applies.
#[model(table = \"saved_views\")]
#[derive(halogen::SavedViewStore)]
#[saved_view(user = User)]
pub struct SavedView {{
    pub id: Ulid,
    pub user_id: {ty},
    pub panel: String,
    pub resource: String,
    pub name: String,
    pub state: Json<TableState>,
    pub shared: bool,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' saved views, whose rows go with their user.
pub(super) fn saved_views_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"saved_views\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"panel\");
            table.string(\"resource\");
            table.string(\"name\");
            table.json(\"state\");
            table.boolean(\"shared\").default(false);
            table.boolean(\"is_default\").default(false);
            table.timestamps();

            table.index([\"user_id\"]);
            table.index([\"panel\", \"resource\", \"user_id\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the panel's activity log.
pub(super) fn activity_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::events::{{FieldChange, Origin}};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// An entry of the panel's activity log: who did what to which record, and which fields changed.
#[model(table = \"activity_log\")]
#[derive(halogen::ActivityLogStore)]
#[activity_log(user = User)]
pub struct ActivityEntry {{
    pub id: Ulid,
    pub user_id: Option<{ty}>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub origin: Option<Json<Origin>>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the panel's activity log, whose entries outlive their user and their record.
pub(super) fn activity_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"activity_log\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").nullable().constrained().null_on_delete();
            table.string(\"panel\");
            table.string(\"resource\").nullable();
            table.string(\"record_key\").nullable();
            table.string(\"event\");
            table.string(\"batch\").nullable();
            table.string(\"tenant\").nullable();
            table.json(\"origin\").nullable();
            table.json(\"changes\");
            table.timestamp(\"created_at\");

            table.index([\"panel\", \"resource\", \"record_key\", \"created_at\"]);
            table.index([\"user_id\", \"created_at\"]);
            table.index([\"batch\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the discussions' messages.
pub(super) fn discussion_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A message of a discussion of a record or a page, in Markdown, which may reply to another and
/// mention users.
#[model(table = \"halogen_discussion_messages\")]
#[derive(halogen::DiscussionStore)]
#[discussion(user = User)]
pub struct DiscussionMessage {{
    pub id: Ulid,
    pub user_id: Option<{ty}>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<serde_json::Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the discussions' messages, which outlive their author: a deleted message keeps
/// its place in its thread, and `halogen:prune` deletes those of the records that no longer exist.
pub(super) fn discussion_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_discussion_messages\", |table| {{
            table.ulid(\"id\").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string(\"panel\").length(64);
            table.string(\"context_type\").length(128);
            table.string(\"context_key\");
            table.ulid(\"parent_id\").nullable();
            table.{column}(\"user_id\").nullable().constrained().null_on_delete();
            table.text(\"body\");
            table.json(\"mentions\");
            table.timestamp(\"edited_at\").nullable();
            table.timestamp(\"deleted_at\").nullable();
            table.timestamp(\"created_at\");

            table
                .index([\"panel\", \"context_type\", \"context_key\", \"id\"])
                .name(\"halogen_discussion_messages_context_index\");
            table.index([\"parent_id\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}
