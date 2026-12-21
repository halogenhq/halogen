//! The manager that `make:halogen-resource Customer --generate` writes beside the resource.

use halogen::HasOptions;
use halogen::form::{
    DateTimePicker, Form, Select, TextInput, Textarea, TimePicker, Toggle,
};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::models::{Customer, Order, OrderStatus, ShippingMethod, User};

#[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
impl halogen::RelationManagerHooks for OrdersRelationManager {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .required()
                .max_length(20)
                .unique(),
            Select::new(Order::status).enum_options(),
            TextInput::new(Order::total).required(),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            Textarea::new(Order::notes),
            DateTimePicker::new(Order::placed_at).required(),
            DateTimePicker::new(Order::shipped_at),
            TextInput::new(Order::lock_version),
            Select::new(Order::shipping_method).enum_options(),
            Toggle::new(Order::gift_wrap),
            TimePicker::new(Order::deliver_after),
            Select::relationship(Order::user_id, User::name).label("User"),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::id).label("ID").sortable(),
                TextColumn::new(Order::number).sortable().searchable(),
                TextColumn::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .sortable(),
                TextColumn::new(Order::total).numeric(2).sortable(),
                TextColumn::new(Order::shipping_country)
                    .sortable()
                    .searchable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
                TextColumn::new(Order::shipped_at).date_time().sortable(),
                TextColumn::new(Order::created_at)
                    .date_time()
                    .sortable()
                    .toggleable(),
                TextColumn::new(Order::updated_at)
                    .date_time()
                    .sortable()
                    .toggleable(),
                TextColumn::new(Order::lock_version).numeric(0).sortable(),
                TextColumn::new(Order::shipping_method)
                    .badge()
                    .labels(ShippingMethod::options())
                    .sortable(),
                IconColumn::new(Order::gift_wrap).boolean(),
                TextColumn::new(Order::deliver_after).sortable(),
            ))
            .filters((
                SelectFilter::new(Order::status).options(OrderStatus::options()),
                SelectFilter::new(Order::shipping_method)
                    .options(ShippingMethod::options()),
                TernaryFilter::new(Order::gift_wrap),
                SelectFilter::relationship(Order::user, User::name).label("User"),
            ))
    }
}
