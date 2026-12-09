use halogen::action::{ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::form::{ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea, ToggleButtons};
use halogen::table::{SortDirection, Tab, Table, TextColumn};
use halogen::{Color, HasColor, HasIcon, HasOptions, Icon};

use crate::admin::Department;
use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped, UseCustomerCountry};
use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

/// The customers' orders, newest first, which the team ships from the list.
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// The order beside an aside that keeps where it is on its way in view.
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Flex::new().from(ContainerSize::Xl3).schema((
            Section::new("Order").columns(2).schema((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name)
                    .label("Customer")
                    .searchable()
                    .required(),
                TextInput::new(Order::total).prefix("$").required().min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100)
                    .suffix_action::<UseCustomerCountry>(),
                DateTimePicker::new(Order::placed_at).required(),
                Textarea::new(Order::notes).rows(3).column_span_full(),
            )),
            Section::new("Status").without_grow().schema((
                ToggleButtons::new(Order::status)
                    .options(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icons(OrderStatus::icons())
                    .default(OrderStatus::Pending)
                    .columns(1),
                DateTimePicker::new(Order::shipped_at),
            )),
        )),))
    }

    /// The team works through the orders by status, from the tabs, and finds one by its number or
    /// its customer's name.
    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number)
                    .label("Order")
                    .prefix("#")
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .description(Order::shipping_country)
                    .sortable()
                    .searchable(),
                TextColumn::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icon_using(|order: &Order| Some(order.status.icon()))
                    .sortable(),
                TextColumn::count(Order::items).label("Items"),
                TextColumn::new(Order::total).money("USD").sortable(),
                TextColumn::new(Order::placed_at).label("Placed").date_time().sortable(),
            ))
            .tabs([
                Tab::new("all"),
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Order::status, OrderStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("processing")
                    .icon(Icon::Package)
                    .filter(Order::status, OrderStatus::Processing)
                    .badge_count()
                    .badge_color(Color::Info),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
                Tab::new("delivered")
                    .icon(Icon::PackageCheck)
                    .filter(Order::status, OrderStatus::Delivered),
                Tab::new("cancelled")
                    .icon(Icon::CircleX)
                    .filter(Order::status, OrderStatus::Cancelled),
            ])
            .search_placeholder("Search by order number or customer")
            .default_sort(Order::placed_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<MarkAsShipped>()
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<MarkSelectedAsShipped>().add::<DeleteBulkAction>()
    }
}
