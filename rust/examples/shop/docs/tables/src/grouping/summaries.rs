//! The samples of docs/tables/summaries.md.

pub mod add_summary_column {
    //#region tables/grouping/summaries-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Sum, Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock).summarize(Sum::new()),
            ))
        }
    }
    //#endregion tables/grouping/summaries-1
}

pub mod several {
    use crate::models::*;
    use halogen::table::{Average, Sum, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/summaries/average
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock).summarize((Sum::new(), Average::new())),
        ))
        //#endregion tables/summaries/average
    }
}

pub mod inputs {
    use crate::models::*;
    use halogen::table::{Sum, Table, TextColumn, TextInputColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/summaries/inputs
        table.columns((
            TextColumn::new(Product::name),
            TextInputColumn::new(Product::stock)
                .suffix("units")
                .summarize(Sum::new()),
        ))
        //#endregion tables/summaries/inputs
    }
}

pub mod pick_summaries {
    use crate::models::*;
    use halogen::table::{Count, Range, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/summaries-2
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::placed_at)
                .date()
                .summarize(Range::new()),
            TextColumn::new(Order::shipped_at)
                .date()
                .summarize(Count::new()),
        ))
        //#endregion tables/grouping/summaries-2
    }
}

pub mod count_icons {
    use crate::models::*;
    use halogen::Icon;
    use halogen::table::{Count, IconColumn, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/summaries-count-icons
        table.columns((
            TextColumn::new(Order::number),
            IconColumn::new(Order::gift_wrap)
                .true_icon(Icon::Gift)
                .labels([(true, "Gift wrapped"), (false, "Plain")])
                .summarize(Count::new().icons()),
        ))
        //#endregion tables/grouping/summaries-count-icons
    }
}

pub mod custom {
    use crate::models::*;
    use halogen::table::{CustomSummary, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/summaries/custom
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::shipping_country).summarize(
                CustomSummary::<i64>::new(
                    "countries",
                    Order::shipping_country.count_distinct(),
                )
                .label("Countries"),
            ),
        ))
        //#endregion tables/summaries/custom
    }
}

pub mod label_summary_pin_locale {
    use crate::models::*;
    use halogen::table::{Sum, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/grouping/summaries-4
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock)
                .summarize(Sum::new().label("Units").locale("de-DE")),
        ))
        //#endregion tables/grouping/summaries-4
    }
}
