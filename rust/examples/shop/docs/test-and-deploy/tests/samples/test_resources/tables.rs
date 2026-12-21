//! Samples for docs/test-and-deploy/test-resources.md.

mod search_sort_filter_list {
    //#region test-and-deploy/test-resources/tables-1
    use app::admin::resources::ProductResource;
    use app::models::{Category, Product, ProductStatus, User};
    use halogen::table::SortDirection;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_catalog_finds_the_active_headphones(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let headphones = create!(Category::factory() { name: "Headphones" }).await?;
        let aria = create!(Product::factory() {
            category: &headphones,
            name: "Aria headphones",
            status: ProductStatus::Active,
        })
        .await?;
        let solo = create!(Product::factory() {
            category: &headphones,
            name: "Solo headphones",
            status: ProductStatus::Active,
        })
        .await?;
        let draft = create!(Product::factory() {
            category: &headphones,
            name: "Echo headphones",
            status: ProductStatus::Draft,
        })
        .await?;

        app.halogen()
            .search("headphones")
            .sort(Product::name, SortDirection::Desc)
            .filter(Product::status, ProductStatus::Active)
            .filter_relationship(Product::category, headphones.id)
            .index::<ProductResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_table_filter_exists("status")
            .assert_count_table_records(2)
            .assert_can_see_table_records([&aria.slug, &solo.slug])
            .assert_can_not_see_table_records([&draft.slug])
            .equals("records.data.0.name", "Solo headphones");
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/tables-1
}

mod test_table_another_source {
    //#region test-and-deploy/test-resources/tables-3
    use std::collections::BTreeMap;

    use app::models::User;
    use halogen::table::{
        SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
        source_problems,
    };
    use laravel::testing::prelude::*;
    use serde::Serialize;

    /// A parcel that the carrier reports late, by its tracking number.
    #[derive(halogen::Row, Serialize, Clone)]
    pub struct LateParcel {
        #[row(key)]
        pub tracking: String,
        pub days_late: i64,
    }

    /// The carrier's report, which lists its parcels in whatever order they arrive.
    pub struct CarrierReport(Vec<LateParcel>);

    impl TableSource<User> for CarrierReport {
        type Row = LateParcel;

        const SORTABLE: &'static [&'static str] = &["days_late", "tracking"];

        async fn records(
            &self,
            query: &SourceQuery,
            _user: &User,
        ) -> laravel::Result<SourcePage<LateParcel>> {
            let mut rows = self.0.clone();
            for &(field, direction) in query.sort.iter().rev() {
                rows.sort_by(|a, b| {
                    let order = match field {
                        "days_late" => a.days_late.cmp(&b.days_late),
                        _ => a.tracking.cmp(&b.tracking),
                    };
                    if direction == SortDirection::Desc {
                        order.reverse()
                    } else {
                        order
                    }
                });
            }
            let total = rows.len() as u64;
            let offset = query.offset() as usize;
            let rows = rows
                .into_iter()
                .skip(offset)
                .take(query.per_page as usize)
                .collect();
            Ok(SourcePage {
                rows,
                total: Some(total),
            })
        }
    }

    #[laravel::test]
    async fn parcels_that_tie_keep_one_order(_app: Application) -> laravel::Result<()> {
        let table = Table::new()
            .columns((
                TextColumn::new(LateParcel::tracking),
                TextColumn::new(LateParcel::days_late).sortable(),
            ))
            .paginated([2]);
        assert!(
            source_problems::<User, CarrierReport>("Late parcels", &table).is_empty()
        );

        let staff = User::factory().staff().create().await?;
        let late = |tracking: &str| LateParcel {
            tracking: tracking.into(),
            days_late: 3,
        };
        let report = CarrierReport(vec![late("1Z-D"), late("1Z-A"), late("1Z-C")]);
        let mut tracking = Vec::new();
        for page in [1, 2] {
            let query = SourceQuery {
                search: None,
                sort: vec![
                    ("days_late", SortDirection::Desc),
                    ("tracking", SortDirection::Asc),
                ],
                filters: BTreeMap::new(),
                page,
                per_page: 2,
            };
            let rows = report.records(&query, &staff).await?.rows;
            tracking.extend(rows.into_iter().map(|row| row.tracking));
        }
        assert_eq!(tracking, ["1Z-A", "1Z-C", "1Z-D"]);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/tables-3
}
