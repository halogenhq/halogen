//! The samples of docs/resources/drafts-and-publishing.md.

pub mod publish {
    //#region resources/drafts-and-publishing/publish
    use halogen::form::{Form, SaveButton, TextInput, Textarea, ToggleButtons};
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
                Textarea::new(Product::description)
                    .required_if(Product::status, ProductStatus::Active),
                ToggleButtons::new(Product::status)
                    .enum_options()
                    .default(ProductStatus::Draft)
                    .grouped(),
            ))
            .save_buttons([
                SaveButton::new("publish").set(Product::status, ProductStatus::Active)
            ])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextColumn::new(Product::status).badge(),
            ))
        }
    }
    //#endregion resources/drafts-and-publishing/publish
}

pub mod options {
    use halogen::form::{Form, SaveButton, TextInput, Toggle, ToggleButtons, field};
    use halogen::schema::Operation;

    use crate::models::{Product, ProductPolicy, ProductStatus};

    pub fn several(form: Form<Product>) -> Form<Product> {
        //#region resources/drafts-and-publishing/several
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status).enum_options().grouped(),
            Toggle::new(Product::featured),
        ))
        .save_buttons([
            SaveButton::new("publish").set(Product::status, ProductStatus::Active),
            SaveButton::new("feature")
                .label("Publish on the home page")
                .set(Product::status, ProductStatus::Active)
                .set(Product::featured, true),
        ])
        //#endregion resources/drafts-and-publishing/several
    }

    pub fn conditions(form: Form<Product>) -> Form<Product> {
        //#region resources/drafts-and-publishing/conditions
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status).enum_options().grouped(),
        ))
        .save_buttons([
            SaveButton::new("publish")
                .set(Product::status, ProductStatus::Active)
                .visible_when(field(Product::status).eq(ProductStatus::Draft)),
            SaveButton::new("take-off-sale")
                .set(Product::status, ProductStatus::Archived)
                .hidden_when(field(Product::status).eq(ProductStatus::Draft))
                .hidden_on(Operation::Create),
        ])
        //#endregion resources/drafts-and-publishing/conditions
    }

    pub fn access(form: Form<Product>) -> Form<Product> {
        //#region resources/drafts-and-publishing/access
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status)
                .enum_options()
                .grouped()
                .editable_for(ProductPolicy::publish),
        ))
        .save_buttons([
            SaveButton::new("publish").set(Product::status, ProductStatus::Active)
        ])
        //#endregion resources/drafts-and-publishing/access
    }

    pub fn button_access(form: Form<Product>) -> Form<Product> {
        //#region resources/drafts-and-publishing/button-access
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status).enum_options().grouped(),
        ))
        .save_buttons([SaveButton::new("publish")
            .set(Product::status, ProductStatus::Active)
            .visible_for(ProductPolicy::publish)])
        //#endregion resources/drafts-and-publishing/button-access
    }
}
