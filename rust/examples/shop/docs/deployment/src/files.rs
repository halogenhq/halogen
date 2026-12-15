//! The samples of docs/rust/deployment/files.md.

pub mod choose_disk_each_kind {
    //#region deployment/files/1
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
    //#endregion deployment/files/1
}

pub mod keep_files_disk_private {
    //#region deployment/files/3
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .files_disk("local")
    }
    //#endregion deployment/files/3
}

pub mod limit_users_upload {
    //#region deployment/files/5
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .max_pending_upload_bytes(200 * 1024 * 1024)
    }
    //#endregion deployment/files/5
}

pub mod keep_export_files_long {
    //#region deployment/files/6
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .exports_retention(30.days())
    }
    //#endregion deployment/files/6
}
