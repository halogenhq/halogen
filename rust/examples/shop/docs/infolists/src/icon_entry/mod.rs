//! The samples of docs/infolists/icon-entry.md.

pub mod code_entry;
pub mod color_entry;
pub mod image_entry;
pub mod key_value_entry;
pub mod progress_entry;
pub mod sparkline_entry;

pub mod icons {
    //#region infolists/icon-entry/8
    use halogen::entries::{IconEntry, Infolist};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([IconEntry::new(Order::status)
                .enum_icons()
                .enum_colors()
                .enum_labels()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion infolists/icon-entry/8
}

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/1
            IconEntry::new(Product::featured)
                .boolean()
                .labels([(true, "On the home page"), (false, "Not featured")]),
            //#endregion infolists/icon-entry/1
        ])
    }
}

pub mod boolean {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/4
            IconEntry::new(Product::featured).boolean(),
            //#endregion infolists/icon-entry/4
        ])
    }
}

pub mod true_icon {
    use crate::models::*;
    use halogen::Icon;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/5
            IconEntry::new(Product::featured)
                .true_icon(Icon::Star)
                .false_icon(Icon::Minus),
            //#endregion infolists/icon-entry/5
        ])
    }
}

pub mod true_color {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    //#region infolists/icon-entry/6
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([IconEntry::new(Product::featured).true_color(Color::Info)])
    }
    //#endregion infolists/icon-entry/6
}

pub mod false_color {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/7
            IconEntry::new(Product::featured).false_color(Color::Danger),
            //#endregion infolists/icon-entry/7
        ])
    }
}

pub mod icon_only {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/icon-entry/9
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([IconEntry::new(Product::featured).boolean().icon_only()])
    }
    //#endregion infolists/icon-entry/9
}

pub mod size {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::IconSize;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/10
            IconEntry::new(Product::featured)
                .boolean()
                .size(IconSize::Medium),
            //#endregion infolists/icon-entry/10
        ])
    }
}

pub mod stored {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Category>) -> Infolist<Category> {
        infolist.components([
            //#region infolists/icon-entry/stored
            IconEntry::new(Category::icon),
            //#endregion infolists/icon-entry/stored
        ])
    }
}

pub mod of_record {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::{Color, Icon};
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/icon-entry/of-record
            // An open order with a note shows a red speech bubble.
            IconEntry::new(Order::status)
                .enum_icons()
                .enum_colors()
                .enum_labels()
                .icon_with(|order: &Order| {
                    (order.status.is_open() && order.notes.is_some())
                        .then_some(Icon::MessageSquare)
                })
                .color_with(|order: &Order| {
                    (order.status.is_open() && order.notes.is_some())
                        .then_some(Color::Danger)
                }),
            //#endregion infolists/icon-entry/of-record
        ])
    }
}

pub mod wrap {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([
            //#region infolists/icon-entry/11
            IconEntry::new(Customer::contact_channels)
                .enum_icons()
                .enum_labels()
                .wrap(),
            //#endregion infolists/icon-entry/11
        ])
    }
}
