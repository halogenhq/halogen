use halogen::action::{
    ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction,
    ViewAction,
};
use halogen::ai::AiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::export::ExportAction;
use halogen::form::{
    Checkbox, ContainerSize, Date, DateTimePicker, Flex, Form, Hidden, Radio, Section,
    Select, TextInput, Textarea, TimePicker, ToggleButtons,
};
use halogen::relation_manager::RelationManagers;
use halogen::table::{
    Average, BooleanConstraint, Count, DateConstraint, DateFilter, Group,
    NumberConstraint, QueryBuilder, RelationshipConstraint, SelectConstraint,
    SortDirection, Sum, Tab, Table, TextColumn, TextConstraint,
};
use halogen::{Color, HasColor, HasIcon, HasOptions, Icon};
use laravel::time::{ToSpan, civil};

use crate::admin::Department;
use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped, UseCustomerCountry};
use crate::admin::relation_managers::ItemsRelationManager;
use crate::models::{Customer, Order, OrderPolicy, OrderStatus, ShippingMethod, User};

/// The customers' orders, newest first, which the team ships and exports from the list.
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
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
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100)
                    .suffix_action::<UseCustomerCountry>(),
                DateTimePicker::new(Order::placed_at)
                    .required()
                    .before_date(Date::Now),
                // Couriers deliver from 8 am to 8 pm, on the half hour.
                TimePicker::new(Order::deliver_after)
                    .min_time(civil::time(8, 0, 0, 0))
                    .max_time(civil::time(20, 0, 0, 0))
                    .minutes_step(30)
                    .helper_text("When the customer is home to take the parcel."),
                // Whoever enters an order took it.
                Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
                Radio::new(Order::shipping_method)
                    .enum_options()
                    .default(ShippingMethod::Standard),
                Checkbox::new(Order::gift_wrap)
                    .helper_text("Ships without its prices on the packing slip."),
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

    /// The team works through the orders by status, from the tabs, and finds one by its
    /// number or its customer's name.
    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number)
                    .label("Order")
                    .prefix("#")
                    .sortable()
                    .searchable()
                    .summarize(Count::new().label("Orders")),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .description(Order::shipping_country)
                    .sortable()
                    .searchable(),
                TextColumn::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icon_with(|order: &Order| Some(order.status.icon()))
                    // An open order placed more than two days ago turns red.
                    .color_with(|order: &Order| {
                        let overdue = (laravel::now() - 48.hours()).timestamp();
                        (order.status.is_open() && order.placed_at < overdue)
                            .then_some(Color::Danger)
                    })
                    .sortable(),
                TextColumn::count(Order::items).label("Items"),
                TextColumn::new(Order::total)
                    .money("USD")
                    .sortable()
                    .summarize((Sum::new(), Average::new())),
                TextColumn::new(Order::placed_at)
                    .label("Placed")
                    .date_time()
                    .sortable(),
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
            .groups((
                Group::new(Order::status)
                    .labels(OrderStatus::options())
                    .collapsible(),
                Group::date(Order::placed_at)
                    .label("Day placed")
                    .descending(),
            ))
            .filters((
                DateFilter::new(Order::placed_at).label("Placed"),
                QueryBuilder::new().label("Segment").constraints((
                    TextConstraint::new(Order::shipping_country).label("Ships to"),
                    SelectConstraint::new(Order::status).options(OrderStatus::options()),
                    NumberConstraint::new(Order::total),
                    DateConstraint::new(Order::placed_at).label("Placed"),
                    DateConstraint::new(Order::shipped_at).label("Shipped"),
                    BooleanConstraint::new(Order::gift_wrap),
                    RelationshipConstraint::new(Order::items),
                )),
            ))
            .search_placeholder("Search by order number or customer")
            .default_sort(Order::placed_at, SortDirection::Desc)
    }

    /// The orders that the list matches, in its order, as a file of the columns that the
    /// team sees in the list.
    fn export(action: ExportAction<Order>) -> ExportAction<Order> {
        action
    }

    /// The View page reads the order as the form lays it out, beside where it is on its
    /// way, with what the customer ordered under it.
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((Flex::new().from(ContainerSize::Xl3).schema((
            Section::new("Order").columns(2).schema((
                TextEntry::new(Order::number).prefix("#"),
                TextEntry::relationship(Order::customer, Customer::name)
                    .label("Customer"),
                TextEntry::new(Order::total).money("USD"),
                TextEntry::new(Order::shipping_country),
                TextEntry::new(Order::placed_at).label("Placed").date_time(),
                TextEntry::new(Order::notes)
                    .placeholder("No notes")
                    .column_span_full(),
            )),
            Section::new("Status").without_grow().schema((
                TextEntry::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
                TextEntry::new(Order::shipped_at)
                    .label("Shipped")
                    .since()
                    .placeholder("Not shipped"),
            )),
        )),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ItemsRelationManager>()
    }

    //#region getting-started/tutorial-actions/3
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<MarkAsShipped>().group(
            ActionGroup::new()
                .add::<ViewAction>()
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion getting-started/tutorial-actions/3

    //#region getting-started/tutorial-actions/5
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<MarkSelectedAsShipped>()
            .add::<DeleteBulkAction>()
    }
    //#endregion getting-started/tutorial-actions/5

    /// AI clients read the orders without their notes, ship them, and delete one once the
    /// user confirms it.
    //#region integrations/resource-access/orders
    fn ai() -> AiAccess<Self> {
        AiAccess::read()
            .description("Orders awaiting shipment or already with the carrier.")
            .delete()
            .action::<MarkAsShipped>()
            .bulk_action::<MarkSelectedAsShipped>()
            .without_fields([Order::notes])
    }
    //#endregion integrations/resource-access/orders
}
