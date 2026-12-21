//! The samples of docs/forms/layout.md.

pub mod group_related_fields_sections {
    //#region forms/layout/compose-1
    use halogen::form::{
        ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, Section, Select,
        TextInput, Toggle, ToggleButtons,
    };
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((Flex::new().from(ContainerSize::Xl3).schema((
                Group::new().schema((
                    Section::new("Details").columns(2).schema((
                        TextInput::new(Product::name).required().max_length(255),
                        TextInput::new(Product::slug)
                            .derive_from(Product::name, Derive::Slug)
                            .required()
                            .unique(),
                    )),
                    Section::new("Pricing & inventory").columns(3).schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0)
                            .mask(Money {
                                thousands: ',',
                                decimal: '.',
                                precision: 2,
                            }),
                        TextInput::new(Product::sku)
                            .label("SKU")
                            .required()
                            .max_length(32),
                        TextInput::new(Product::stock)
                            .min_value(0)
                            .default(0)
                            .suffix("units"),
                    )),
                    Section::new("Media").schema((FileUpload::new(Product::images)
                        .hidden_label()
                        .image()
                        .disk("public")
                        .directory("products")
                        .reorderable()
                        .max_files(8),)),
                )),
                Group::new().without_grow().schema((
                    Section::new("Status").schema((
                        ToggleButtons::new(Product::status)
                            .options(ProductStatus::options())
                            .colors(ProductStatus::colors())
                            .icons(ProductStatus::icons())
                            .default(ProductStatus::Draft)
                            .grouped()
                            .hidden_label(),
                        Toggle::new(Product::featured),
                    )),
                    Section::new("Organization").schema((Select::tree(
                        Product::category_id,
                        Category::name,
                        Category::parent_id,
                    )
                    .label("Category")
                    .required(),)),
                )),
            )),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/layout/compose-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod set_forms_columns {
    //#region forms/layout/compose-2
    use halogen::form::{Form, TextInput, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(3).components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .column_span(1),
            TextInput::new(Order::total)
                .prefix("$")
                .required()
                .column_span(1),
            TextInput::new(Order::shipping_country)
                .required()
                .column_span(1),
            Textarea::new(Order::notes).rows(3).column_span_full(),
        ))
    }
    //#endregion forms/layout/compose-2
}

pub mod container_sizes {
    //#region forms/layout/compose-3
    use halogen::form::{ContainerSize, Form, Grid, Responsive, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Grid::new()
            .columns(
                Responsive::new(1)
                    .from(ContainerSize::Sm, 2)
                    .from(ContainerSize::Xl, 4),
            )
            .schema((
                TextInput::new(Customer::name).required(),
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
                TextInput::new(Customer::country).required(),
            )),))
    }
    //#endregion forms/layout/compose-3
}

pub mod group_fields_tabs {
    //#region forms/layout/compose-4
    use halogen::Icon;
    use halogen::form::{Form, Select, Tab, Tabs, TextInput, Textarea};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Tabs::new()
            .tab(
                Tab::new("Order").icon(Icon::ShoppingCart).schema((
                    TextInput::new(Order::number).prefix("#").required(),
                    Select::relationship(Order::customer_id, Customer::name)
                        .searchable()
                        .required(),
                )),
            )
            .tab(Tab::new("Shipping").icon(Icon::Truck).schema((
                TextInput::new(Order::shipping_country).required(),
                Textarea::new(Order::notes).rows(3),
            ))),))
    }
    //#endregion forms/layout/compose-4
}

pub mod set_labels_beside_inputs {
    //#region forms/layout/compose-5
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Section::new("Contact").inline_label().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),))
    }
    //#endregion forms/layout/compose-5
}

pub mod bound_forms_width {
    //#region forms/layout/compose-6
    use halogen::form::{Form, TextInput, Width};

    use crate::models::Customer;

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.max_width(Width::FourExtraLarge).components((
            TextInput::new(Customer::name).required(),
            TextInput::new(Customer::email).email().required(),
        ))
    }
    //#endregion forms/layout/compose-6
}

pub mod list_sections_above_form {
    //#region forms/layout/compose-7
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.table_of_contents().components((
            Section::new("Details").schema((TextInput::new(Product::name).required(),)),
            Section::new("Inventory").schema((TextInput::new(Product::sku).required(),)),
        ))
    }
    //#endregion forms/layout/compose-7
}
