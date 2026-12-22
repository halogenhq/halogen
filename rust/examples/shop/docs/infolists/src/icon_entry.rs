//! The samples of docs/infolists/icon-entry.md.

pub mod code_entry;
pub mod color_entry;
pub mod image_entry;
pub mod key_value_entry;
pub mod progress_entry;
pub mod sparkline_entry;

pub mod usage {
    //#region infolists/icon-entry/1
    use halogen::entries::{IconEntry, Infolist};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Product, ProductStatus};

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            IconEntry::new(Product::status)
                .icons(ProductStatus::icons())
                .colors(ProductStatus::colors())
                .labels(ProductStatus::options()),
            IconEntry::new(Product::featured)
                .boolean()
                .labels([(true, "On the home page"), (false, "Not featured")]),
        ))
    }
    //#endregion infolists/icon-entry/1
}

pub mod boolean {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/4
            IconEntry::new(Product::featured).boolean(),
            //#endregion infolists/icon-entry/4
        ))
    }
}

pub mod true_icon {
    use crate::models::*;
    use halogen::Icon;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/5
            IconEntry::new(Product::featured)
                .true_icon(Icon::Star)
                .false_icon(Icon::Minus),
            //#endregion infolists/icon-entry/5
        ))
    }
}

pub mod true_color {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    //#region infolists/icon-entry/6
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((IconEntry::new(Product::featured).true_color(Color::Info),))
    }
    //#endregion infolists/icon-entry/6
}

pub mod false_color {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    //#region infolists/icon-entry/7
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((RepeatableEntry::new(Customer::addresses)
            .label("Addresses")
            .schema((
                TextEntry::new(Address::label),
                IconEntry::new(Address::primary).false_color(Color::Gray),
            ))
            .column_span_full(),))
    }
    //#endregion infolists/icon-entry/7
}

pub mod icons {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::{HasColor, HasIcon, HasOptions};
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((
            //#region infolists/icon-entry/8
            IconEntry::new(Order::status)
                .icons(OrderStatus::icons())
                .colors(OrderStatus::colors())
                .labels(OrderStatus::options()),
            //#endregion infolists/icon-entry/8
        ))
    }
}

pub mod icon_only {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/icon-entry/9
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((IconEntry::new(Product::featured).boolean().icon_only(),))
    }
    //#endregion infolists/icon-entry/9
}

pub mod size {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::IconSize;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/icon-entry/10
            IconEntry::new(Product::featured)
                .boolean()
                .size(IconSize::Medium),
            //#endregion infolists/icon-entry/10
        ))
    }
}

pub mod wrap {
    //#region infolists/icon-entry/11
    use halogen::entries::{IconEntry, Infolist};

    use crate::models::Customer;

    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((IconEntry::new(Customer::contact_channels).wrap(),))
    }
    //#endregion infolists/icon-entry/11
}
