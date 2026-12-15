//! The samples of docs/rust/realtime/collaborative-editing.md.

pub mod keep_drafts {
    //#region realtime/collaborative-editing/1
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
    //#endregion realtime/collaborative-editing/1
}

pub mod keep_drafts_2 {
    //#region realtime/collaborative-editing/2
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{CollaborationDraft, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
            .collaboration_drafts::<CollaborationDraft>()
    }
    //#endregion realtime/collaborative-editing/2
}

pub mod make_field_collaborative {
    //#region realtime/collaborative-editing/3
    use halogen::HasOptions;
    use halogen::form::{Form, RichEditor, TextInput, ToggleButtons, field};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                ToggleButtons::new(Product::status).options(ProductStatus::options()),
                // Admins write a description together, until the product is archived.
                RichEditor::new(Product::description)
                    .collaborative()
                    .disabled_when(field(Product::status).eq("archived"))
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion realtime/collaborative-editing/3
}

pub mod keep_prune_old_drafts {
    //#region realtime/collaborative-editing/4
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::{CollaborationDraft, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
            .collaboration_drafts::<CollaborationDraft>()
            .collaboration_draft_retention(7.days())
    }
    //#endregion realtime/collaborative-editing/4
}
