//! The samples of docs/infolists/entries.md.

pub mod usage {
    //#region infolists/entry-basics/1
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            TextEntry::new(Product::price).money("USD"),
        ))
    }
    //#endregion infolists/entry-basics/1
}

pub mod label {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entry-basics/2
            TextEntry::new(Product::sku).label("SKU"),
            //#endregion infolists/entry-basics/2
        ])
    }
}

pub mod hidden_label {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entries/hidden-label
            TextEntry::new(Product::name).hidden_label(),
            //#endregion infolists/entries/hidden-label
        ])
    }
}

pub mod inline_label {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entries/inline-label
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::price).money("USD").inline_label(),
            TextEntry::new(Product::stock).numeric(0).inline_label(),
        ))
    }
    //#endregion infolists/entries/inline-label
}

pub mod placeholder {
    //#region infolists/entry-basics/3
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Order;

    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::shipped_at)
            .date_time()
            .placeholder("Not shipped yet")])
    }
    //#endregion infolists/entry-basics/3
}

pub mod helper_text {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entries/helper-text
            TextEntry::new(Product::stock)
                .numeric(0)
                .helper_text("Reordered below 10 units."),
            //#endregion infolists/entries/helper-text
        ])
    }
}

pub mod tooltip {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entries/tooltip
            TextEntry::new(Product::stock)
                .numeric(0)
                .tooltip("Units on the warehouse's shelf"),
            //#endregion infolists/entries/tooltip
        ])
    }
}

pub mod tooltip_of_record {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/entries/tooltip-of-record
            TextEntry::new(Order::number)
                .tooltip_with(|order: &Order| order.notes.clone()),
            //#endregion infolists/entries/tooltip-of-record
        ])
    }
}

pub mod url {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([
            //#region infolists/entry-basics/7
            TextEntry::new(Customer::email)
                .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
            //#endregion infolists/entry-basics/7
        ])
    }
}

pub mod open_url_in_new_tab {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entries/new-tab
            TextEntry::new(Product::slug)
                .label("Store page")
                .url_with(|product: &Product| {
                    format!("https://shop.example.com/products/{}", product.slug)
                })
                .open_url_in_new_tab(),
            //#endregion infolists/entries/new-tab
        ])
    }
}

pub mod suffix_action {
    //#region infolists/entry-basics/13
    use halogen::action::Actions;
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
            actions.add::<MarkAsShipped>()
        }

        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors()
                .suffix_action::<MarkAsShipped>()])
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion infolists/entry-basics/13
}

pub mod suffix_url_action {
    //#region infolists/entries/suffix-url-action
    use halogen::Icon;
    use halogen::action::UrlAction;
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([TextEntry::new(Product::name).suffix_url_action(
            UrlAction::new("Preview")
                .icon(Icon::ExternalLink)
                .url_with(|product: &Product| {
                    format!(
                        "https://shop.example.com/products/{}?preview=1",
                        product.slug
                    )
                })
                .open_url_in_new_tab(),
        )])
    }
    //#endregion infolists/entries/suffix-url-action
}

pub mod sectionheader_actions {
    //#region infolists/entry-basics/19
    use halogen::action::Actions;
    use halogen::entries::{Infolist, InfolistActions, TextEntry};
    use halogen::form::{Form, Section, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
            actions.add::<MarkAsShipped>()
        }

        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([Section::new("Shipping")
                .header_actions(InfolistActions::new().add::<MarkAsShipped>())
                .schema((
                    TextEntry::new(Order::shipped_at)
                        .date_time()
                        .placeholder("Not shipped yet"),
                    TextEntry::new(Order::shipping_country).label("Ships to"),
                ))])
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion infolists/entry-basics/19
}

pub mod sectionheader_url {
    use halogen::action::UrlAction;
    use halogen::entries::*;
    use halogen::form::Section;

    use crate::models::*;

    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/entries/header-url-action
            Section::new("Customer")
                .header_actions(InfolistActions::new().add_url(
                    UrlAction::new("Open customer").url_with(|order: &Order| {
                        format!("/admin/customers/{}/edit", order.customer_id)
                    }),
                ))
                .schema([TextEntry::new(Order::shipping_country).label("Ships to")]),
            //#endregion infolists/entries/header-url-action
        ])
    }
}

pub mod alignment {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/entries/alignment
            TextEntry::new(Order::total)
                .money("USD")
                .alignment(Alignment::End),
            //#endregion infolists/entries/alignment
        ])
    }
}

pub mod infolistcolumns {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/entry-basics/16
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.columns(3).components((
            TextEntry::new(Product::name),
            TextEntry::new(Product::sku).label("SKU"),
            TextEntry::new(Product::stock).numeric(0),
        ))
    }
    //#endregion infolists/entry-basics/16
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

pub mod column_span_full {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Grid;
    //#region infolists/entries/column-span-full
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([Grid::new().schema((
            TextEntry::new(Order::number),
            TextEntry::new(Order::total).money("USD"),
            TextEntry::new(Order::notes).column_span_full(),
        ))])
    }
    //#endregion infolists/entries/column-span-full
}

pub mod responsive {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::{ContainerSize, Responsive};
    //#region infolists/entries/responsive
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist
            .columns(Responsive::new(1).from(ContainerSize::Lg, 3))
            .components((
                TextEntry::new(Product::name)
                    .column_span(Responsive::new(1).from(ContainerSize::Lg, 2)),
                TextEntry::new(Product::price).money("USD").column_span(1),
            ))
    }
    //#endregion infolists/entries/responsive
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

pub mod sectionvisible {
    //#region infolists/entry-basics/18
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::Section;

    use crate::models::{Product, ProductPolicy};

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([Section::new("Purchasing")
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
            ))])
    }
    //#endregion infolists/entry-basics/18
}

pub mod sectionlazy {
    //#region infolists/entry-basics/17
    use halogen::entries::{CodeEntry, Infolist, TextEntry};
    use halogen::form::{Language, Section};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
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
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/entry-basics/10
            TextEntry::new(Product::cost)
                .money("USD")
                .visible_for(ProductPolicy::view_cost),
            //#endregion infolists/entry-basics/10
        ])
    }
}

pub mod visible_3 {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/entry-basics/12
            TextEntry::new(Order::shipped_at)
                .date_time()
                .visible_with(|order: &Order| order.shipped_at.is_some()),
            //#endregion infolists/entry-basics/12
        ])
    }
}

pub mod entries_forms {
    //#region infolists/entry-basics/21
    use halogen::entries::TextEntry;
    use halogen::form::{Form, Operation, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).prefix("#").required(),
                TextEntry::new(Order::placed_at)
                    .label("Placed")
                    .date_time()
                    .hidden_on(Operation::Create),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion infolists/entry-basics/21
}

pub mod visible_on {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::Operation;
    fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        form.components([
            //#region infolists/entries/visible-on
            TextEntry::new(Order::shipped_at)
                .date_time()
                .placeholder("Not shipped yet")
                .visible_on(Operation::Edit),
            //#endregion infolists/entries/visible-on
        ])
    }
}
