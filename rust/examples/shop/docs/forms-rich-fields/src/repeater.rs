//! The samples of docs/forms/repeater.md.

pub mod builder;

pub mod usage {
    //#region forms/repeater/1
    use halogen::form::*;

    use crate::models::{Address, Customer};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses).schema(address_fields),))
    }

    pub fn address_fields(address: Form<Address>) -> Form<Address> {
        address.components((
            TextInput::new(Address::label).required(),
            TextInput::new(Address::street).required(),
            TextInput::new(Address::city).required(),
            TextInput::new(Address::country).required(),
        ))
    }
    //#endregion forms/repeater/1
}

pub mod usage_2 {
    //#region forms/repeater/2
    use serde::{Deserialize, Serialize};

    /// An address that a customer ships to, one of the list on their record.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct Address {
        pub label: String,
        pub street: String,
        pub city: String,
        #[serde(default)]
        pub postal_code: Option<String>,
        pub country: String,
        #[serde(default)]
        pub primary: bool,
    }
    //#endregion forms/repeater/2
}

/// The options of a list, over the address fields above.
pub mod options {
    use halogen::action::ClientAction;
    use halogen::form::*;
    use halogen::schema::Alignment;

    use super::usage::address_fields;
    use crate::models::{Address, Customer};

    pub fn columns(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/columns
            Repeater::new(Customer::addresses)
                .schema(|address| address_fields(address).columns(2)),
            //#endregion forms/repeater/columns
        ))
    }

    pub fn grid(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/8
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .grid(2),
            //#endregion forms/repeater/8
        ))
    }

    pub fn compact(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/10
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .compact(),
            //#endregion forms/repeater/10
        ))
    }

    pub fn item_label(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/11
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label),
            //#endregion forms/repeater/11
        ))
    }

    pub fn item_numbers(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/12
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .item_numbers(),
            //#endregion forms/repeater/12
        ))
    }

    pub fn without_item_label_truncation(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/13
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::street)
                .without_item_label_truncation(),
            //#endregion forms/repeater/13
        ))
    }

    pub fn add_action(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/14
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .add_action_label("Add address")
                .add_action_alignment(Alignment::Center),
            //#endregion forms/repeater/14
        ))
    }

    pub fn add_between(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/16
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .add_between(),
            //#endregion forms/repeater/16
        ))
    }

    pub fn counts(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/17
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .min_items(1)
                .max_items(2),
            //#endregion forms/repeater/17
        ))
    }

    pub fn default_items(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/default-items
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .default_items(2),
            //#endregion forms/repeater/default-items
        ))
    }

    pub fn processing(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/processing
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .max_items_for_processing(1_000),
            //#endregion forms/repeater/processing
        ))
    }

    pub fn cloneable(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/19
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .cloneable(),
            //#endregion forms/repeater/19
        ))
    }

    pub fn collapsible(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/20
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .collapsible(),
            //#endregion forms/repeater/20
        ))
    }

    pub fn collapsed(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/21
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .collapsed(),
            //#endregion forms/repeater/21
        ))
    }

    pub fn fixed(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/22
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .without_adding()
                .without_deleting(),
            //#endregion forms/repeater/22
        ))
    }

    pub fn requires_delete_confirmation(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/24
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .requires_delete_confirmation(),
            //#endregion forms/repeater/24
        ))
    }

    pub fn extra_item_actions(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/25
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .extra_item_actions([ClientAction::copy("Copy street", Address::street)]),
            //#endregion forms/repeater/25
        ))
    }

    pub fn without_reordering(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/26
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .without_reordering(),
            //#endregion forms/repeater/26
        ))
    }

    pub fn reorderable_buttons(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/27
            Repeater::new(Customer::addresses)
                .schema(address_fields)
                .item_label(Address::label)
                .reorderable_with_buttons(),
            //#endregion forms/repeater/27
        ))
    }

    pub fn distinct(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/distinct
            Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label).required().distinct(),
                    TextInput::new(Address::street).required(),
                    TextInput::new(Address::city).required(),
                    TextInput::new(Address::country).required(),
                    Toggle::new(Address::primary).distinct(),
                ))
            }),
            //#endregion forms/repeater/distinct
        ))
    }
}

pub mod guides {
    use halogen::form::*;
    use halogen::schema::Alignment;
    use laravel::db::Json;
    use laravel::model::{BelongsTo, HasMany, model};
    use laravel::time::Timestamp;

    /// A buying guide on the store.
    #[model]
    pub struct Guide {
        pub id: i64,
        pub title: String,
        pub tips: Json<Vec<Tip>>,
        pub links: Json<Vec<Link>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
        #[has_many]
        pub steps: HasMany<GuideStep>,
    }

    #[model]
    pub struct GuideStep {
        pub id: i64,
        pub guide_id: i64,
        pub title: String,
        pub position: i32,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
        #[belongs_to]
        pub guide: BelongsTo<Guide>,
    }

    //#region forms/repeater/9
    #[derive(
        Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, halogen::Input,
    )]
    pub struct Tip {
        pub text: String,
    }

    pub fn tips(form: Form<Guide>) -> Form<Guide> {
        form.components((Repeater::new(Guide::tips)
            .simple(TextInput::new(Tip::text).hidden_label().required()),))
    }
    //#endregion forms/repeater/9

    //#region forms/repeater/7
    #[derive(
        Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, halogen::Input,
    )]
    pub struct Link {
        pub label: String,
        pub url: String,
        #[serde(default)]
        pub new_tab: bool,
    }

    pub fn links(form: Form<Guide>) -> Form<Guide> {
        form.components((Repeater::new(Guide::links)
            .schema(|link: Form<Link>| {
                link.components((
                    TextInput::new(Link::label).required(),
                    TextInput::new(Link::url).url().required(),
                    Toggle::new(Link::new_tab),
                ))
            })
            .table([
                TableColumn::new("Label"),
                TableColumn::new("Address"),
                TableColumn::new("New tab"),
            ]),))
    }
    //#endregion forms/repeater/7

    pub fn link_columns(form: Form<Guide>) -> Form<Guide> {
        form.components((
            //#region forms/repeater/table-columns
            Repeater::new(Guide::links)
                .schema(|link: Form<Link>| {
                    link.components((
                        TextInput::new(Link::label).required(),
                        TextInput::new(Link::url).url().required(),
                        Toggle::new(Link::new_tab),
                    ))
                })
                .table([
                    TableColumn::new("Label").mark_as_required().width("10rem"),
                    TableColumn::new("Address").hidden_header_label(),
                    TableColumn::new("Open in another tab")
                        .wrap_header()
                        .alignment(Alignment::Center)
                        .width("6rem"),
                ]),
            //#endregion forms/repeater/table-columns
        ))
    }

    pub fn steps(form: Form<Guide>) -> Form<Guide> {
        form.components((
            //#region forms/repeater/order-column
            Repeater::has_many(Guide::steps)
                .schema(|step: Form<GuideStep>| {
                    step.components((TextInput::new(GuideStep::title).required(),))
                })
                .order_column(GuideStep::position),
            //#endregion forms/repeater/order-column
        ))
    }
}

pub mod repeaterhas_many {
    use crate::models::{Order, OrderItem, Product};
    use halogen::form::*;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/repeater/28
            Repeater::has_many(Order::items)
                .schema(|item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name)
                            .searchable()
                            .required(),
                        TextInput::new(OrderItem::quantity).required().min_value(1),
                        TextInput::new(OrderItem::unit_price)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                    ))
                })
                .table([
                    TableColumn::new("Product").mark_as_required(),
                    TableColumn::new("Quantity")
                        .mark_as_required()
                        .width("8rem"),
                    TableColumn::new("Unit price")
                        .mark_as_required()
                        .width("10rem"),
                ])
                .label("Items")
                .add_action_label("Add item"),
            //#endregion forms/repeater/28
        ))
    }
}

pub mod lists_inside_related_record {
    //#region forms/repeater/29
    use halogen::form::{DateTimePicker, Form, Repeater, Select, TextInput};

    use crate::models::{Customer, Order, OrderItem, Product};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::has_many(Customer::orders).schema(
            |order: Form<Order>| {
                order.columns(2).components((
                    TextInput::new(Order::number).required().max_length(20),
                    TextInput::new(Order::total)
                        .prefix("$")
                        .required()
                        .min_value(0.0),
                    TextInput::new(Order::shipping_country)
                        .required()
                        .max_length(100),
                    DateTimePicker::new(Order::placed_at).required(),
                    Repeater::has_many(Order::items)
                        .schema(|item: Form<OrderItem>| {
                            item.components((
                                Select::relationship(
                                    OrderItem::product_id,
                                    Product::name,
                                )
                                .label("Product")
                                .required(),
                                TextInput::new(OrderItem::quantity)
                                    .required()
                                    .min_value(1),
                                TextInput::new(OrderItem::unit_price)
                                    .prefix("$")
                                    .required()
                                    .min_value(0.0),
                            ))
                        })
                        .column_span_full(),
                ))
            },
        ),))
    }
    //#endregion forms/repeater/29
}

pub mod files_related_record_items {
    //#region forms/repeater/30
    use halogen::form::{FileUpload, Form, Repeater, TextInput};

    use crate::models::{Category, Product};

    pub fn form(form: Form<Category>) -> Form<Category> {
        form.components((Repeater::has_many(Category::products)
            .schema(|product: Form<Product>| {
                product.components((
                    TextInput::new(Product::name).required().max_length(255),
                    FileUpload::new(Product::manual)
                        .disk("public")
                        .directory("manuals")
                        .accepted_file_types(["application/pdf"]),
                ))
            })
            .label("Manuals")
            .without_adding()
            .without_deleting(),))
    }
    //#endregion forms/repeater/30
}

pub mod hooks_related_records {
    //#region forms/repeater/31
    use halogen::form::{Form, Repeater, Select, TextInput};

    use crate::models::{Order, OrderItem, Product, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Repeater::has_many(Order::items)
            .schema(item_fields)
            .after_create(async |item: &OrderItem, _user: &User| {
                restock(item.product_id, -item.quantity).await
            })
            .after_delete(async |item: &OrderItem, _user: &User| {
                restock(item.product_id, item.quantity).await
            }),))
    }

    fn item_fields(item: Form<OrderItem>) -> Form<OrderItem> {
        item.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .required(),
            TextInput::new(OrderItem::quantity).required().min_value(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    async fn restock(product_id: i64, units: i32) -> laravel::Result<()> {
        Product::query()
            .filter(Product::id.eq(product_id))
            .increment(Product::stock, units)
            .await?;
        Ok(())
    }
    //#endregion forms/repeater/31

    pub mod checked {
        use halogen::form::{Form, Repeater};

        use super::item_fields;
        use crate::models::{Order, OrderItem, OrderStatus, User};

        pub fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                //#region forms/repeater/item-hooks
                Repeater::has_many(Order::items)
                    .schema(item_fields)
                    .after_save(async |item: &OrderItem, _user: &User| {
                        let mut order = Order::find_or_fail(item.order_id).await?;
                        order.update().status(OrderStatus::Pending).await?;
                        Ok(())
                    })
                    .before_delete(async |item: &OrderItem, _user: &User| {
                        let order = Order::find_or_fail(item.order_id).await?;
                        if order.shipped_at.is_some() {
                            return Err(laravel::abort_with(
                                409,
                                "This order has shipped. Its items can't be deleted.",
                            ));
                        }
                        Ok(())
                    }),
                //#endregion forms/repeater/item-hooks
            ))
        }
    }
}

pub mod records_of_a_join_table {
    use halogen::form::*;
    use laravel::model::{BelongsToMany, join_row, model};
    use laravel::time::Timestamp;

    use crate::models::Product;

    #[model]
    pub struct Supplier {
        pub id: i64,
        pub name: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
        #[belongs_to_many]
        pub products: BelongsToMany<Product, Supply>,
    }

    #[join_row(table = "product_supplier")]
    pub struct Supply {
        #[default]
        pub preferred: bool,
        pub lead_time_days: Option<i32>,
    }

    pub fn form(form: Form<Supplier>) -> Form<Supplier> {
        form.components((
            //#region forms/repeater/join-rows
            Repeater::belongs_to_many(Supplier::products, Product::name)
                .related_label("Product")
                .schema(|supply: Form<Supply>| {
                    supply.columns(2).components((
                        Toggle::new(Supply::preferred),
                        TextInput::new(Supply::lead_time_days)
                            .suffix("days")
                            .min_value(1),
                    ))
                }),
            //#endregion forms/repeater/join-rows
        ))
    }
}
