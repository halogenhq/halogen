//! Samples for docs/production/queues-and-files.md.

pub mod choose_disk_each_kind {
    //#region test-and-deploy/workers/files-1
    use halogen::form::{FileUpload, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required(),
                FileUpload::new(Product::images)
                    .image()
                    .disk("public")
                    .directory("products")
                    .max_files(8),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion test-and-deploy/workers/files-1
}

pub mod keep_files_disk_private {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/workers/files-3
            .files_disk("local")
        //#endregion test-and-deploy/workers/files-3
    }
}

pub mod limit_users_upload {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/workers/files-5
            .max_pending_upload_bytes(200 * 1024 * 1024)
        //#endregion test-and-deploy/workers/files-5
    }
}

pub mod keep_export_files_long {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/workers/files-6
            .exports_retention(30.days())
        //#endregion test-and-deploy/workers/files-6
    }
}
