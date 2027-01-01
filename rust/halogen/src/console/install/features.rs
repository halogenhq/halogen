//! The tables of the panel's optional features: the models and the migration that each one's flag
//! writes, with the users' key type in their `user_id`.

use syn::{Fields, Item, Type};

use super::{Options, USER_MODEL};
use crate::console::edit;
use crate::console::model::Model;

/// An optional feature that keeps tables of its own.
pub(super) struct Feature {
    pub(super) models: &'static [FeatureModel],
    pub(super) migration: Migration,
    /// Whether its tables have a `user_id`.
    pub(super) has_user: bool,
    /// The panel's call that turns it on, and what to paste when the panel hasn't got it.
    pub(super) call: &'static str,
    pub(super) title: &'static str,
    pub(super) code: &'static str,
}

pub(super) struct FeatureModel {
    /// Its file's name in `src/models`, and its type's.
    pub(super) module: &'static str,
    pub(super) name: &'static str,
    pub(super) stub: &'static str,
}

/// A migration's template, and the end of its file's name, which says whether the application has it.
pub(super) struct Migration {
    pub(super) suffix: &'static str,
    pub(super) stub: &'static str,
}

impl Options {
    /// The features whose tables the flags ask for.
    pub(super) fn features(&self) -> impl Iterator<Item = &'static Feature> {
        [
            (self.notifications, &NOTIFICATIONS),
            (self.saved_views, &SAVED_VIEWS),
            (self.dashboard_layouts, &DASHBOARD_LAYOUTS),
            (self.activity_log, &ACTIVITY_LOG),
            (self.discussions, &DISCUSSIONS),
            (self.discussions, &DISCUSSION_MUTES),
            (self.collaboration, &COLLABORATION),
            (self.ai, &ACCESS_TOKENS),
            (self.ai, &OAUTH),
            (self.assistant, &ASSISTANT),
        ]
        .into_iter()
        .filter_map(|(asked, feature)| asked.then_some(feature))
    }
}

static NOTIFICATIONS: Feature = Feature {
    models: &[FeatureModel {
        module: "database_notification",
        name: "DatabaseNotification",
        stub: "model.database-notification.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_notifications_table.rs",
        stub: "migration.notifications.rs.stub",
    },
    has_user: true,
    call: ".database_notifications::<",
    title: "Show the notifications in the panel, in src/admin/mod.rs",
    code: "use crate::models::DatabaseNotification;

Panel::new(AdminPolicy::view_panel)
    .database_notifications::<DatabaseNotification>()",
};

static SAVED_VIEWS: Feature = Feature {
    models: &[FeatureModel {
        module: "saved_view",
        name: "SavedView",
        stub: "model.saved-view.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_saved_views_table.rs",
        stub: "migration.saved-views.rs.stub",
    },
    has_user: true,
    call: ".saved_views::<",
    title: "Give the lists their Views menus, in src/admin/mod.rs",
    code: "use crate::models::SavedView;

Panel::new(AdminPolicy::view_panel)
    .saved_views::<SavedView>()",
};

static DASHBOARD_LAYOUTS: Feature = Feature {
    models: &[FeatureModel {
        module: "dashboard_layout",
        name: "DashboardLayout",
        stub: "model.dashboard-layout.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_dashboard_layouts_table.rs",
        stub: "migration.dashboard-layouts.rs.stub",
    },
    has_user: true,
    call: ".dashboard_layouts::<",
    title: "Let each user arrange the dashboards, in src/admin/mod.rs",
    code: "use crate::models::DashboardLayout;

Panel::new(AdminPolicy::view_panel)
    .dashboard_layouts::<DashboardLayout>()",
};

static ACTIVITY_LOG: Feature = Feature {
    models: &[FeatureModel {
        module: "activity_entry",
        name: "ActivityEntry",
        stub: "model.activity-entry.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_activity_log_table.rs",
        stub: "migration.activity-log.rs.stub",
    },
    has_user: true,
    call: ".activity_log::<",
    title: "Keep the panel's activity log, with its Activity page, in src/admin/mod.rs",
    code: "use crate::models::ActivityEntry;

Panel::new(AdminPolicy::view_panel)
    .activity_log::<ActivityEntry>()
    .activity_log_page(AdminPolicy::view_activity)",
};

static DISCUSSIONS: Feature = Feature {
    models: &[FeatureModel {
        module: "discussion_message",
        name: "DiscussionMessage",
        stub: "model.discussion-message.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_halogen_discussion_messages_table.rs",
        stub: "migration.discussion-messages.rs.stub",
    },
    has_user: true,
    call: ".discussions::<",
    title: "Keep the discussions in src/admin/mod.rs, after the database notifications that they notify through, and \
            give a resource one with `#[halogen::resource(.., discussions)]`",
    code: "use crate::models::DiscussionMessage;

Panel::new(AdminPolicy::view_panel)
    .database_notifications::<DatabaseNotification>()
    .discussions::<DiscussionMessage>()",
};

static DISCUSSION_MUTES: Feature = Feature {
    models: &[FeatureModel {
        module: "discussion_mute",
        name: "DiscussionMute",
        stub: "model.discussion-mute.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_halogen_discussion_mutes_table.rs",
        stub: "migration.discussion-mutes.rs.stub",
    },
    has_user: true,
    call: ".discussion_mutes::<",
    title: "Let users mute a thread and turn the discussions' emails off, in src/admin/mod.rs, after the discussions",
    code: "use crate::models::DiscussionMute;

Panel::new(AdminPolicy::view_panel)
    .database_notifications::<DatabaseNotification>()
    .discussions::<DiscussionMessage>()
    .discussion_mutes::<DiscussionMute>()",
};

static COLLABORATION: Feature = Feature {
    models: &[FeatureModel {
        module: "collaboration_draft",
        name: "CollaborationDraft",
        stub: "model.collaboration-draft.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_halogen_collaboration_drafts_table.rs",
        stub: "migration.collaboration-drafts.rs.stub",
    },
    has_user: false,
    call: ".collaboration_drafts::<",
    title: "Keep the collaborative fields' drafts, in src/admin/mod.rs",
    code: "use crate::models::CollaborationDraft;

Panel::new(AdminPolicy::view_panel)
    .collaboration_drafts::<CollaborationDraft>()",
};

static ACCESS_TOKENS: Feature = Feature {
    models: &[FeatureModel {
        module: "access_token",
        name: "AccessToken",
        stub: "model.access-token.rs.stub",
    }],
    migration: Migration {
        suffix: "_create_halogen_access_tokens_table.rs",
        stub: "migration.access-tokens.rs.stub",
    },
    has_user: true,
    call: ".access_tokens::<",
    title: "Keep the users' personal access tokens, in src/admin/mod.rs",
    code: "use crate::models::AccessToken;

Panel::new(AdminPolicy::view_panel)
    .access_tokens::<AccessToken>()",
};

static OAUTH: Feature = Feature {
    models: &[
        FeatureModel {
            module: "oauth_client",
            name: "OauthClient",
            stub: "model.oauth-client.rs.stub",
        },
        FeatureModel {
            module: "oauth_consent",
            name: "OauthConsent",
            stub: "model.oauth-consent.rs.stub",
        },
        FeatureModel {
            module: "oauth_authorization_code",
            name: "OauthAuthorizationCode",
            stub: "model.oauth-authorization-code.rs.stub",
        },
        FeatureModel {
            module: "oauth_token",
            name: "OauthToken",
            stub: "model.oauth-token.rs.stub",
        },
        FeatureModel {
            module: "oauth_identity",
            name: "OauthIdentity",
            stub: "model.oauth-identity.rs.stub",
        },
    ],
    migration: Migration {
        suffix: "_create_halogen_oauth_tables.rs",
        stub: "migration.oauth.rs.stub",
    },
    has_user: true,
    call: ".oauth::<",
    title: "Let AI clients and scripts connect with OAuth, in src/admin/mod.rs",
    code: "use crate::models::{AccessToken, OauthClient};
use halogen::ai::Mcp;

Panel::new(AdminPolicy::view_panel)
    .mcp(Mcp::new())
    .access_tokens::<AccessToken>()
    .oauth::<OauthClient>()",
};

static ASSISTANT: Feature = Feature {
    models: &[
        FeatureModel {
            module: "conversation",
            name: "Conversation",
            stub: "model.conversation.rs.stub",
        },
        FeatureModel {
            module: "conversation_message",
            name: "ConversationMessage",
            stub: "model.conversation-message.rs.stub",
        },
        FeatureModel {
            module: "screen",
            name: "Screen",
            stub: "model.screen.rs.stub",
        },
    ],
    migration: Migration {
        suffix: "_create_halogen_conversations_tables.rs",
        stub: "migration.conversations.rs.stub",
    },
    has_user: true,
    call: ".conversations::<",
    title: "Turn the assistant on, in src/admin/mod.rs, then name its provider in .env, such as \
            `AI_PROVIDER=anthropic` with `ANTHROPIC_API_KEY`",
    code: "use crate::models::{Conversation, Screen};
use halogen::assistant::Assistant;

Panel::new(AdminPolicy::view_panel)
    .conversations::<Conversation>()
    .screens::<Screen>()
    .assistant(Assistant::new())",
};

/// The workflow tables that run an import, unless a migration declares them already, and the table
/// that records each import's written rows.
pub(super) const WORKFLOWS: Migration = Migration {
    suffix: "_create_workflow_tables.rs",
    stub: "migration.workflow.rs.stub",
};
pub(super) const IMPORTED_ROWS: Migration = Migration {
    suffix: "_create_imported_rows_table.rs",
    stub: "migration.imported-rows.rs.stub",
};

/// The type of the users' key, which a feature's `user_id` holds, the column that it takes and the
/// foreign key to the users' table.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct UserKey {
    ty: String,
    column: &'static str,
    reference: String,
}

impl Default for UserKey {
    fn default() -> Self {
        Self {
            ty: "i64".to_owned(),
            column: "foreign_id",
            reference: "constrained()".to_owned(),
        }
    }
}

impl UserKey {
    /// The key of the `User` struct in `source`: its `id` field, when its type is one that a model key
    /// may have.
    pub(super) fn of(source: &str) -> Result<Self, String> {
        let file = edit::parse(source).ok_or_else(|| format!("{USER_MODEL} isn't Rust that this command can read"))?;
        let id = file
            .items
            .iter()
            .find_map(|item| match item {
                Item::Struct(user) if user.ident == "User" => match &user.fields {
                    Fields::Named(fields) => fields
                        .named
                        .iter()
                        .find(|field| field.ident.as_ref().is_some_and(|name| name == "id")),
                    _ => None,
                },
                _ => None,
            })
            .ok_or_else(|| format!("{USER_MODEL} has no `User` with an `id`"))?;
        let ty = match &id.ty {
            Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
            _ => None,
        }
        .unwrap_or_default();
        let column = match ty.as_str() {
            "i16" | "i32" | "i64" | "u16" | "u32" | "u64" => "foreign_id",
            "Uuid" => "foreign_uuid",
            "Ulid" => "foreign_ulid",
            "String" => "string",
            _ => {
                return Err(format!(
                    "Can't tell the column of `User::id` in {USER_MODEL}: write the models and migrations that hold \
                     it by hand"
                ));
            }
        };
        let table = Model::parse(source, "User")?.table;
        // `constrained()` finds the table by the column's name.
        let reference = if table == "users" {
            "constrained()".to_owned()
        } else {
            format!("references({table:?})")
        };
        Ok(Self { ty, column, reference })
    }

    /// What the templates of a feature's models and migration fill in.
    pub(super) fn values(&self) -> [(&str, &str); 4] {
        [
            ("ids", if self.ty == "Uuid" { "{Ulid, Uuid}" } else { "Ulid" }),
            ("user_key", &self.ty),
            ("user_key_column", self.column),
            ("user_reference", &self.reference),
        ]
    }
}
