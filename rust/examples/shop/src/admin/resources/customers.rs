use halogen::entries::{
    Alignment, IconEntry, Infolist, RepeatableEntry, TableColumn, TextEntry,
};
use halogen::form::{
    CheckboxList, Form, FusedGroup, Repeater, Slider, TagsInput, TextInput, Toggle,
};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{FontWeight, Table, TernaryFilter, TextColumn, TextSize};
use halogen::{HasColor, HasDescription, HasOptions, Icon};
use laravel::db::Builder;
use laravel::validation::Rule;

use crate::admin::Department;
use crate::models::{
    Address, Customer, CustomerPolicy, Newsletter, Order, OrderStatus, User,
};

/// The people who buy from the shop: a list that searches them by name and finds those
/// who never ordered, and the form that writes how to reach them, the discount a loyal
/// customer takes, the newsletters they asked for and the addresses they ship to. A
/// customer's View page reads their orders as the rows of a table and their addresses as
/// cards.
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    navigation_icon = Icon::Users,
    navigation_group = Department::Sales,
    navigation_sort = 2,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    //#region resources/imports/1
    fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
        action
            .columns([
                ImportColumn::new(Customer::name)
                    .required_mapping()
                    .example("Olivia Martin"),
                ImportColumn::new(Customer::email)
                    .required_mapping()
                    .guess(["E-mail", "Email address"])
                    .example("olivia@example.com"),
                ImportColumn::new(Customer::phone)
                    .sensitive()
                    .ignore_blank_state(),
                ImportColumn::new(Customer::country)
                    .required_mapping()
                    .example("Canada"),
            ])
            .resolve_record(Customer::email)
    }
    //#endregion resources/imports/1

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
            Slider::new(Customer::discount)
                .max_value(30)
                .step(5)
                .helper_text("Percent off every order the customer places."),
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions())
                .columns(2)
                .bulk_toggleable(),
            TagsInput::new(Customer::tags)
                .suggestions(["wholesale", "vip", "press"])
                .tag_rules([Rule::alpha_dash(), Rule::max_length(20)])
                .max_items(5),
            Repeater::new(Customer::addresses)
                .schema(|address: Form<Address>| {
                    address.components((
                        TextInput::new(Address::label).required().max_length(50),
                        TextInput::new(Address::street).required(),
                        FusedGroup::new("Postal code and city").columns(3).schema((
                            TextInput::new(Address::postal_code).max_length(20),
                            TextInput::new(Address::city)
                                .required()
                                .max_length(100)
                                .column_span(2),
                        )),
                        TextInput::new(Address::country).required().max_length(100),
                        // One address at most is the primary.
                        Toggle::new(Address::primary).distinct().helper_text(
                            "Where an order ships unless the customer picks another.",
                        ),
                    ))
                })
                .item_label(Address::label),
        ))
    }

    /// A customer as the team reads them when they write in: how to reach them, their
    /// orders as the rows of a table, and their addresses as cards.
    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((
            TextEntry::new(Customer::name)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
            TextEntry::new(Customer::email)
                .icon(Icon::Mail)
                .url_with(|customer: &Customer| format!("mailto:{}", customer.email))
                .copyable(),
            TextEntry::new(Customer::phone)
                .icon(Icon::Phone)
                .placeholder("No phone"),
            TextEntry::new(Customer::country),
            TextEntry::new(Customer::created_at)
                .label("Customer since")
                .date(),
            RepeatableEntry::relationship(Customer::orders)
                .label("Orders")
                .placeholder("No orders yet")
                .schema((
                    TextEntry::new(Order::number).prefix("#"),
                    TextEntry::new(Order::status)
                        .badge()
                        .labels(OrderStatus::options())
                        .colors(OrderStatus::colors()),
                    TextEntry::new(Order::total).money("USD"),
                    TextEntry::new(Order::placed_at).date(),
                ))
                .table([
                    TableColumn::new("Order"),
                    TableColumn::new("Status"),
                    TableColumn::new("Total")
                        .alignment(Alignment::End)
                        .width("8rem"),
                    TableColumn::new("Placed"),
                ])
                .column_span_full(),
            RepeatableEntry::new(Customer::addresses)
                .label("Addresses")
                .placeholder("No addresses")
                .grid(2)
                .columns(2)
                .schema((
                    TextEntry::new(Address::label)
                        .hidden_label()
                        .weight(FontWeight::Medium),
                    IconEntry::new(Address::primary)
                        .boolean()
                        .labels([(true, "Primary"), (false, "Other")])
                        .icon_only(),
                    TextEntry::new(Address::street).column_span_full(),
                    TextEntry::new(Address::city),
                    TextEntry::new(Address::country),
                ))
                .without_max_items_for_processing()
                .column_span_full(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((
                TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .sortable()
                    .searchable(),
                TextColumn::new(Customer::country).sortable(),
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .sortable(),
                TextColumn::new(Customer::created_at)
                    .label("Customer since")
                    .date()
                    .sortable(),
            ))
            .filters((TernaryFilter::query("has_orders")
                .label("Has ordered")
                .true_label("Has ordered")
                .false_label("Never ordered"),))
    }

    /// The customers with an order, or with none.
    #[ternary("has_orders")]
    fn has_orders(
        query: Builder<Customer>,
        _user: &User,
        value: Option<bool>,
    ) -> Builder<Customer> {
        match value {
            Some(true) => query.has(Customer::orders),
            Some(false) => query.doesnt_have(Customer::orders),
            None => query,
        }
    }
}
