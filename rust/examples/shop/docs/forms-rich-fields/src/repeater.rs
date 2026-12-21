//! The samples of docs/forms/repeater.md.

pub mod builder;

pub mod usage {
    //#region forms/repeater/1
    use halogen::form::{Form, Repeater, TextInput, Toggle};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Address, Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
                Repeater::new(Customer::addresses)
                    .schema(|address: Form<Address>| {
                        address.columns(2).components((
                            TextInput::new(Address::label).required().max_length(50),
                            // One address at most is the primary.
                            Toggle::new(Address::primary).distinct(),
                            TextInput::new(Address::street)
                                .required()
                                .column_span_full(),
                            TextInput::new(Address::postal_code).max_length(20),
                            TextInput::new(Address::city).required().max_length(100),
                            TextInput::new(Address::country).required().max_length(100),
                        ))
                    })
                    .item_label(Address::label)
                    .add_action_label("Add address")
                    .max_items(5)
                    .collapsible()
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/repeater/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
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

pub mod table {
    //#region forms/repeater/7
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .table([
                TableColumn::new("Label"),
                TableColumn::new("Street"),
                TableColumn::new("City"),
                TableColumn::new("Country"),
            ]),))
    }
    //#endregion forms/repeater/7
}

pub mod grid {
    //#region forms/repeater/8
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .grid(2),))
    }
    //#endregion forms/repeater/8
}

pub mod simple {
    use crate::models::{Address, Customer};
    use halogen::form::*;
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/repeater/9
            Repeater::new(Customer::addresses)
                .simple(TextInput::new(Address::street).required()),
            //#endregion forms/repeater/9
        ))
    }
}

pub mod compact {
    //#region forms/repeater/10
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .compact(),))
    }
    //#endregion forms/repeater/10
}

pub mod item_label {
    //#region forms/repeater/11
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label),))
    }
    //#endregion forms/repeater/11
}

pub mod item_numbers {
    //#region forms/repeater/12
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .item_numbers(),))
    }
    //#endregion forms/repeater/12
}

pub mod without_item_label_truncation {
    //#region forms/repeater/13
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::street)
            .without_item_label_truncation(),))
    }
    //#endregion forms/repeater/13
}

pub mod add_action_label {
    //#region forms/repeater/14
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .add_action_label("Add address"),))
    }
    //#endregion forms/repeater/14
}

pub mod add_action_alignment {
    //#region forms/repeater/15
    use halogen::form::*;
    use halogen::schema::Alignment;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .add_action_alignment(Alignment::End),))
    }
    //#endregion forms/repeater/15
}

pub mod add_between {
    //#region forms/repeater/16
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .add_between(),))
    }
    //#endregion forms/repeater/16
}

pub mod max_items {
    //#region forms/repeater/17
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .max_items(2),))
    }
    //#endregion forms/repeater/17
}

pub mod cloneable {
    //#region forms/repeater/19
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .cloneable(),))
    }
    //#endregion forms/repeater/19
}

pub mod collapsible {
    //#region forms/repeater/20
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .collapsible(),))
    }
    //#endregion forms/repeater/20
}

pub mod collapsed {
    //#region forms/repeater/21
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .collapsed(),))
    }
    //#endregion forms/repeater/21
}

pub mod without_adding {
    //#region forms/repeater/22
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .without_adding(),))
    }
    //#endregion forms/repeater/22
}

pub mod without_deleting {
    //#region forms/repeater/23
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .without_deleting(),))
    }
    //#endregion forms/repeater/23
}

pub mod requires_delete_confirmation {
    //#region forms/repeater/24
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .requires_delete_confirmation(),))
    }
    //#endregion forms/repeater/24
}

pub mod extra_item_actions {
    //#region forms/repeater/25
    use halogen::action::ClientAction;
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .extra_item_actions([ClientAction::copy("Copy street", Address::street)]),))
    }
    //#endregion forms/repeater/25
}

pub mod without_reordering {
    //#region forms/repeater/26
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .without_reordering(),))
    }
    //#endregion forms/repeater/26
}

pub mod reorderable_buttons {
    //#region forms/repeater/27
    use halogen::form::*;

    use crate::models::Address;
    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Repeater::new(Customer::addresses)
            .schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label),
                    TextInput::new(Address::street),
                    TextInput::new(Address::city),
                    TextInput::new(Address::country),
                ))
            })
            .item_label(Address::label)
            .reorderable_with_buttons(),))
    }
    //#endregion forms/repeater/27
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

    fn form(form: Form<Customer>) -> Form<Customer> {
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
                                .required(),
                                TextInput::new(OrderItem::quantity)
                                    .required()
                                    .min_value(1),
                                TextInput::new(OrderItem::unit_price)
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

    fn form(form: Form<Category>) -> Form<Category> {
        form.components((Repeater::has_many(Category::products)
            .schema(|product: Form<Product>| {
                product.components((
                    TextInput::new(Product::name).required().max_length(255),
                    FileUpload::new(Product::manual)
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

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Repeater::has_many(Order::items)
            .schema(|item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name).required(),
                    TextInput::new(OrderItem::quantity).required().min_value(1),
                    TextInput::new(OrderItem::unit_price)
                        .required()
                        .min_value(0.0),
                ))
            })
            .after_create(async |item: &OrderItem, _user: &User| {
                restock(item.product_id, -item.quantity).await
            })
            .after_delete(async |item: &OrderItem, _user: &User| {
                restock(item.product_id, item.quantity).await
            }),))
    }

    async fn restock(product_id: i64, quantity: i32) -> laravel::Result<()> {
        match Product::find(product_id).await? {
            Some(mut product) => {
                let stock = product.stock + quantity;
                product.update().stock(stock).await
            }
            None => Ok(()),
        }
    }
    //#endregion forms/repeater/31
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
