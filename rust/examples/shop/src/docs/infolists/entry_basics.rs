//! The samples of docs/rust/infolists/entry-basics.md.

pub mod usage {
    //#region infolists/entry-basics/1
    use halogen::Icon;
    use halogen::action::UrlAction;
    use halogen::entries::{Alignment, Infolist, TextEntry};

    use crate::models::{Product, ProductPolicy};

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.columns(2).components((
            TextEntry::new(Product::name)
                .hidden_label()
                .column_span_full(),
            TextEntry::new(Product::slug)
                .label("Store page")
                .column_span(1)
                .url_with(|product: &Product| {
                    format!("https://shop.example.com/products/{}", product.slug)
                })
                .open_url_in_new_tab()
                .suffix_url_action(
                    UrlAction::new("Preview")
                        .icon(Icon::ExternalLink)
                        .url_with(|product: &Product| {
                            format!(
                                "https://shop.example.com/products/{}?preview=1",
                                product.slug,
                            )
                        })
                        .open_url_in_new_tab(),
                ),
            TextEntry::new(Product::price)
                .money("USD")
                .inline_label()
                .column_span(1),
            TextEntry::new(Product::cost)
                .money("USD")
                .inline_label()
                .placeholder("Not set")
                .helper_text("What the supplier charges for one.")
                .visible_for(ProductPolicy::view_cost)
                .column_span(1),
            TextEntry::new(Product::stock)
                .numeric(0)
                .column_span(1)
                .alignment(Alignment::End)
                .tooltip("Units on the warehouse's shelf"),
        ))
    }
    //#endregion infolists/entry-basics/1
}

pub mod label {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/entry-basics/2
            TextEntry::new(Product::sku).label("SKU"),
            //#endregion infolists/entry-basics/2
        ))
    }
}

pub mod placeholder {
    //#region infolists/entry-basics/3
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Order;

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((TextEntry::new(Order::shipped_at)
            .date_time()
            .placeholder("Not shipped yet"),))
    }
    //#endregion infolists/entry-basics/3
}

pub mod column_span {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entry-basics/4
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.columns(3).components((
            TextEntry::new(Product::name).column_span(2),
            TextEntry::new(Product::price).money("USD").column_span(1),
        ))
    }
    //#endregion infolists/entry-basics/4
}

pub mod column_start {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entry-basics/5
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.columns(3).components((
            TextEntry::new(Product::name).column_span(1).column_start(2),
            TextEntry::new(Product::sku).label("SKU").column_span(1),
        ))
    }
    //#endregion infolists/entry-basics/5
}

pub mod column_order {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entry-basics/6
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::sku).label("SKU").column_span(1),
            TextEntry::new(Product::name)
                .column_span(1)
                .column_order(-1),
        ))
    }
    //#endregion infolists/entry-basics/6
}

pub mod url {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((
            //#region infolists/entry-basics/7
            TextEntry::new(Customer::email)
                .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
            //#endregion infolists/entry-basics/7
        ))
    }
}

pub mod hidden {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Operation;
    fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        form.components((
            //#region infolists/entry-basics/8
            TextEntry::new(Order::created_at)
                .label("Created")
                .since()
                .hidden_on(Operation::Create),
            //#endregion infolists/entry-basics/8
        ))
    }
}

pub mod visible {
    //#region infolists/entry-basics/9
    use laravel::auth::policy;

    use crate::models::User;

    pub struct ProductPolicy;

    #[policy]
    impl ProductPolicy {
        pub fn view_cost(user: &User) -> bool {
            user.is_admin()
        }
    }
    //#endregion infolists/entry-basics/9
}

pub mod visible_2 {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            //#region infolists/entry-basics/10
            TextEntry::new(Product::cost)
                .money("USD")
                .visible_for(ProductPolicy::view_cost),
            //#endregion infolists/entry-basics/10
        ))
    }
}

pub mod visible_3 {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((
            //#region infolists/entry-basics/12
            TextEntry::new(Order::shipped_at)
                .date_time()
                .visible_with(|order: &Order| order.shipped_at.is_some()),
            //#endregion infolists/entry-basics/12
        ))
    }
}

pub mod suffix_action {
    //#region infolists/entry-basics/13
    use halogen::entries::{Infolist, TextEntry};
    use halogen::{HasColor, HasOptions};

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Order, OrderStatus};

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((TextEntry::new(Order::status)
            .badge()
            .labels(OrderStatus::options())
            .colors(OrderStatus::colors())
            .suffix_action::<MarkAsShipped>(),))
    }
    //#endregion infolists/entry-basics/13
}

pub mod infolistcolumns {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entry-basics/16
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.columns(3).components((
            TextEntry::new(Product::name).column_span(1),
            TextEntry::new(Product::sku).label("SKU").column_span(1),
            TextEntry::new(Product::stock).numeric(0).column_span(1),
        ))
    }
    //#endregion infolists/entry-basics/16
}

pub mod sectionlazy {
    //#region infolists/entry-basics/17
    use halogen::entries::{CodeEntry, Infolist, TextEntry};
    use halogen::form::{Language, Section};

    use crate::models::Product;

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name).column_span_full(),
            Section::new("Search engines").lazy().collapsible().schema((
                TextEntry::new(Product::keywords).separator(",").badge(),
                CodeEntry::new(Product::structured_data).language(Language::Json),
            )),
        ))
    }
    //#endregion infolists/entry-basics/17
}

pub mod sectionvisible {
    //#region infolists/entry-basics/18
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::Section;

    use crate::models::{Product, ProductPolicy};

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((Section::new("Purchasing")
            .visible_for(ProductPolicy::view_cost)
            .visible_with(|product: &Product| product.cost.is_some())
            .schema((
                TextEntry::new(Product::cost).money("USD"),
                TextEntry::computed("margin", |product: &Product| {
                    product
                        .cost
                        .as_ref()
                        .map(|cost| product.price.clone() - cost.clone())
                })
                .money("USD"),
            )),))
    }
    //#endregion infolists/entry-basics/18
}

pub mod sectionheader_actions {
    //#region infolists/entry-basics/19
    use halogen::entries::{Infolist, InfolistActions, TextEntry};
    use halogen::form::Section;

    use crate::admin::actions::MarkAsShipped;
    use crate::models::Order;

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((Section::new("Shipping")
            .header_actions(InfolistActions::new().add::<MarkAsShipped>())
            .schema((
                TextEntry::new(Order::shipped_at)
                    .date_time()
                    .placeholder("Not shipped yet"),
                TextEntry::new(Order::shipping_country).label("Ships to"),
            )),))
    }
    //#endregion infolists/entry-basics/19
}

pub mod entries_forms {
    //#region infolists/entry-basics/21
    use halogen::entries::TextEntry;
    use halogen::form::{Form, Operation, TextInput};

    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required(),
            TextEntry::new(Order::created_at)
                .label("Created")
                .since()
                .date_time_tooltip()
                .hidden_on(Operation::Create),
        ))
    }
    //#endregion infolists/entry-basics/21
}
