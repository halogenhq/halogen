//! The samples of docs/forms/layout.md.

pub mod usage {
    //#region forms/layout/grid-and-flex-1
    use halogen::form::{
        ContainerSize, Form, Grid, Responsive, Section, Select, TextInput,
    };
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug).required().unique(),
                Select::relationship(Product::category_id, Category::name).required(),
                Section::new("Pricing & inventory").schema((Grid::new()
                    .columns(Responsive::new(1).from(ContainerSize::Md, 3))
                    .schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                        TextInput::new(Product::sku)
                            .required()
                            .max_length(32)
                            .unique(),
                        TextInput::new(Product::stock).min_value(0).suffix("units"),
                    )),)),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/layout/grid-and-flex-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod column_span {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/layout/grid-and-flex-2
            Grid::new().columns(3).schema((
                TextInput::new(Product::name)
                    .column_span(Responsive::new(1).from(ContainerSize::Xl2, 2)),
                TextInput::new(Product::sku),
            )),
            //#endregion forms/layout/grid-and-flex-2
        ))
    }
}

pub mod forms_grid {
    use crate::models::Customer;
    use halogen::form::*;
    //#region forms/layout/grid-and-flex-3
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.columns(2).components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email)
                .email()
                .required()
                .column_span(1),
            TextInput::new(Customer::phone).tel().column_span(1),
        ))
    }
    //#endregion forms/layout/grid-and-flex-3
}

pub mod from {
    use crate::models::{Category, Product};
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/layout/grid-and-flex-4
            Flex::new().from(ContainerSize::Xl3).schema((
                Group::new().schema((Section::new("Details").columns(2).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug).required().unique(),
                )),)),
                Group::new().without_grow().schema((
                    Section::new("Status").schema((Toggle::new(Product::featured),)),
                    Section::new("Organization").schema((Select::tree(
                        Product::category_id,
                        Category::name,
                        Category::parent_id,
                    )
                    .required(),)),
                )),
            )),
            //#endregion forms/layout/grid-and-flex-4
        ))
    }
}
