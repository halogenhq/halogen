//! The samples of docs/tables/custom-data.md.

pub mod client_side;

pub mod describe_each_row {
    //#region tables/custom-data/1
    use laravel::numeric::Decimal;
    use serde::Serialize;

    /// A service of the carrier's, with what it costs to ship one of the shop's parcels.
    #[derive(halogen::Row, Serialize, Clone)]
    pub struct ShippingRate {
        #[row(key)]
        pub service: String,
        pub price: Decimal,
        pub days: i32,
    }
    //#endregion tables/custom-data/1
}

pub mod implement_source_page {
    use super::describe_each_row::ShippingRate;

    //#region tables/custom-data/2
    use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};

    use crate::models::User;

    pub struct CarrierRates;

    impl TableSource<User> for CarrierRates {
        type Row = ShippingRate;

        const SORTABLE: &'static [&'static str] = &["price", "service"];

        async fn records(
            &self,
            query: &SourceQuery,
            _user: &User,
        ) -> laravel::Result<SourcePage<ShippingRate>> {
            let mut rates = carrier::rates().await?;
            for &(field, direction) in query.sort.iter().rev() {
                rates.sort_by(|a, b| {
                    let order = match field {
                        "price" => a.price.cmp(&b.price),
                        _ => a.service.cmp(&b.service),
                    };
                    if direction == SortDirection::Desc {
                        order.reverse()
                    } else {
                        order
                    }
                });
            }
            let total = rates.len() as u64;
            let rows = rates
                .into_iter()
                .skip(query.offset() as usize)
                .take(query.per_page as usize)
                .collect();
            Ok(SourcePage {
                rows,
                total: Some(total),
            })
        }
    }
    //#endregion tables/custom-data/2
    mod carrier {
        pub async fn rates() -> laravel::Result<Vec<super::ShippingRate>> {
            Ok(Vec::new())
        }
    }
}

pub mod show_source_on_page {
    use super::describe_each_row::ShippingRate;
    use super::implement_source_page::CarrierRates;

    //#region tables/custom-data/page
    use halogen::PageTable;
    use halogen::form::Form;
    use halogen::table::{SortDirection, Table, TextColumn};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    #[halogen::page(policy = AdminPolicy::view_panel)]
    impl halogen::Page for ShippingRatesPage {
        fn components(form: Form<()>) -> Form<()> {
            form
        }

        fn table() -> Option<PageTable<User>> {
            let table = Table::new()
                .columns((
                    TextColumn::new(ShippingRate::service),
                    TextColumn::new(ShippingRate::price).money("USD").sortable(),
                    TextColumn::new(ShippingRate::days)
                        .numeric(0)
                        .suffix(" days"),
                ))
                .default_sort(ShippingRate::price, SortDirection::Asc)
                .paginated([2, 10, 25]);
            Some(PageTable::source(CarrierRates, table))
        }
    }
    //#endregion tables/custom-data/page
}
