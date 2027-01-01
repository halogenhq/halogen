//! The samples of docs/panels/collaboration.md.

pub mod keep_drafts {
    //#region panels/collaboration/1
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    /// The draft of a collaborative field of a record, which its open forms write
    /// together until one of them saves.
    #[model(table = "halogen_collaboration_drafts")]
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
    //#endregion panels/collaboration/1
}

pub mod keep_drafts_2 {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{CollaborationDraft, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/collaboration/2
            .broadcasting()
            .collaboration_drafts::<CollaborationDraft>()
        //#endregion panels/collaboration/2
    }
}

pub mod make_field_collaborative {
    //#region panels/collaboration/3
    use halogen::form::{Form, RichEditor, TextInput, ToggleButtons, field};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                ToggleButtons::new(Product::status).enum_options(),
                // Admins write a description together, until the product is archived.
                RichEditor::new(Product::description)
                    .collaborative()
                    .disabled_when(field(Product::status).eq("archived"))
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
    //#endregion panels/collaboration/3
}

pub mod keep_prune_old_drafts {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::{CollaborationDraft, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/collaboration/4
            .broadcasting()
            .collaboration_drafts::<CollaborationDraft>()
            .collaboration_draft_retention(7.days())
        //#endregion panels/collaboration/4
    }
}

pub mod turn_discussions {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, DiscussionMessage, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/collaboration/discussions-1
            .database_notifications::<DatabaseNotification>()
            .discussions::<DiscussionMessage>()
            .broadcasting()
        //#endregion panels/collaboration/discussions-1
    }
}

pub mod keep_mutes {
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    /// A thread that a user muted, or without one a user who gets no email of the
    /// discussions.
    #[model(table = "halogen_discussion_mutes")]
    #[derive(halogen::DiscussionMuteStore)]
    pub struct DiscussionMute {
        pub id: Ulid,
        pub panel: String,
        pub user_id: i64,
        pub thread_id: Option<Ulid>,
        pub created_at: Timestamp,
    }
}

pub mod let_users_mute {
    use halogen::{DiscussionReason, Panel};
    use halogen_react::React;

    use super::keep_mutes::DiscussionMute;
    use crate::models::{DatabaseNotification, DiscussionMessage, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/collaboration/mutes-2
            .database_notifications::<DatabaseNotification>()
            .discussions::<DiscussionMessage>()
            .discussion_mail([DiscussionReason::Mention, DiscussionReason::Reply])
            .discussion_mutes::<DiscussionMute>()
        //#endregion panels/collaboration/mutes-2
    }
}

pub mod give_resources_records_discussion {
    //#region panels/collaboration/discussions-3
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        discussions
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).prefix("#").searchable()])
        }
    }
    //#endregion panels/collaboration/discussions-3
}

pub mod answer_in_discussion {
    use halogen::Panel;
    use halogen::ai::AiAccess;
    use halogen::assistant::Assistant;
    use halogen::form::{Form, TextInput, ToggleButtons};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Conversation, Order, OrderPolicy, User};

    pub fn panel() -> Panel<User> {
        super::turn_discussions::panel()
            .conversations::<Conversation>()
            .assistant(Assistant::new())
            .resource::<OrderResource>()
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        discussions
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                ToggleButtons::new(Order::status).enum_options(),
                TextInput::new(Order::shipping_country).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).prefix("#").searchable()])
        }

        //#region panels/collaboration/assistant
        fn ai() -> AiAccess<Self> {
            AiAccess::read().discussion_fields((Order::status, Order::shipping_country))
        }
        //#endregion panels/collaboration/assistant
    }
}

pub mod give_page_discussion {
    //#region panels/collaboration/discussions-4
    use halogen::entries::TextEntry;
    use halogen::form::Form;
    use halogen::{Icon, Input};
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};
    use crate::policies::AdminPolicy;

    /// What the shipping desk shows of the day's work.
    #[derive(Input, Serialize, Deserialize)]
    pub struct ShippingDesk {
        pub to_ship: u64,
    }

    #[halogen::page(
        slug = "shipping-desk",
        title = "Shipping desk",
        policy = AdminPolicy::view_panel,
        navigation_icon = Icon::Truck,
        discussions
    )]
    impl halogen::Page for ShippingDeskPage {
        fn components(form: Form<ShippingDesk>) -> Form<ShippingDesk> {
            form.components([
                TextEntry::new(ShippingDesk::to_ship).label("Orders to ship")
            ])
        }

        async fn mount(user: &User) -> laravel::Result<Option<ShippingDesk>> {
            let to_ship = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Processing))
                .count()
                .await?;
            Ok(Some(ShippingDesk { to_ship }))
        }

        async fn moderate_discussion(user: &User) -> laravel::Result<bool> {
            Ok(user.is_admin())
        }
    }
    //#endregion panels/collaboration/discussions-4
}

pub mod decide_who_reads_who {
    //#region panels/collaboration/discussions-5
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        /// The team talks an open order over; a closed order's thread is read-only.
        pub fn discuss(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("A shipped or cancelled order's discussion is closed.")
            }
        }

        /// Admins tidy up any message.
        pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion panels/collaboration/discussions-5
}

pub mod mail_notifications_too {
    use halogen::{DiscussionReason, Panel};
    use halogen_react::React;

    use crate::models::{DatabaseNotification, DiscussionMessage, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/collaboration/discussions-6
            .database_notifications::<DatabaseNotification>()
            .discussions::<DiscussionMessage>()
            .discussion_mail([DiscussionReason::Mention])
        //#endregion panels/collaboration/discussions-6
    }
}
