//! The test samples of docs/rust/forms/repeater.md.

mod testing {
    //#region forms/repeater/32
    use app::admin::resources::CustomerResource;
    use app::models::{Address, Customer, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;

    fn address(label: &str) -> Address {
        Address {
            label: label.to_owned(),
            street: "1 Market Street".to_owned(),
            city: "San Francisco".to_owned(),
            postal_code: None,
            country: "United States".to_owned(),
            primary: true,
        }
    }

    #[laravel::test]
    async fn one_address_is_primary(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;
        let addresses = vec![address("Home"), address("Office")];

        app.halogen()
            .update::<CustomerResource>(
                customer.id,
                FormData::new().set(Customer::addresses, Some(Json(addresses))),
            )
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["addresses.1.primary"]);
        Ok(())
    }
    //#endregion forms/repeater/32
}

// Shop's orders and their lines have no position columns. A packing list orders both levels.
mod packing {
    use std::sync::Mutex;

    use app::models::User;
    use halogen::form::{Form, Repeater, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::testing::prelude::*;
    use halogen::{Panel, any_user};
    use halogen_react::React;
    use laravel::model::{BelongsTo, HasMany, model};
    use laravel::testing::prelude::*;

    laravel::db::migrations!(fn migrations = "tests/packing");

    #[model]
    pub struct Shipment {
        pub id: i64,
        pub destination: String,
        #[has_many]
        pub parcels: HasMany<Parcel>,
    }

    #[model]
    pub struct Parcel {
        pub id: i64,
        pub shipment_id: i64,
        pub label: String,
        #[default]
        pub position: i32,
        #[belongs_to]
        pub shipment: BelongsTo<Shipment>,
        #[has_many]
        pub lines: HasMany<Line>,
    }

    #[model]
    pub struct Line {
        pub id: i64,
        pub parcel_id: i64,
        pub product: String,
        #[default]
        pub position: i32,
        #[belongs_to]
        pub parcel: BelongsTo<Parcel>,
    }

    pub struct PackingPolicy;

    impl PackingPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn create(_user: &User) -> bool {
            true
        }
        pub fn update<M>(_user: &User, _record: &M) -> bool {
            true
        }
        pub fn delete<M>(_user: &User, _record: &M) -> bool {
            true
        }
    }

    pub struct LinePolicy;

    impl LinePolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn create(_user: &User) -> bool {
            true
        }
        pub fn update(_user: &User, _line: &Line) -> bool {
            true
        }
        pub fn delete(user: &User, line: &Line) -> bool {
            line.product != "Ink" || user.is_admin()
        }
    }

    #[derive(Default)]
    struct SavedLines {
        records: Mutex<Vec<(i64, String, i32)>>,
    }

    async fn saved(line: &Line, _user: &User) -> laravel::Result<()> {
        laravel::resolve::<SavedLines>()
            .await?
            .records
            .lock()
            .unwrap()
            .push((line.id, line.product.clone(), line.position));
        if line.product == "Recalled" {
            laravel::abort!(409, "Product recalled.");
        }
        Ok(())
    }

    #[halogen::resource(model = Shipment, policy = PackingPolicy, user = User)]
    impl halogen::ResourceHooks for ShipmentResource {
        fn form(form: Form<Shipment>) -> Form<Shipment> {
            form.components((
                TextInput::new(Shipment::destination).required(),
                Repeater::has_many(Shipment::parcels)
                    .schema(|parcel: Form<Parcel>| {
                        parcel.components((
                            TextInput::new(Parcel::label).required(),
                            Repeater::has_many(Parcel::lines)
                                .schema(|line: Form<Line>| {
                                    line.components((
                                        TextInput::new(Line::product).required(),
                                    ))
                                })
                                .order_column(Line::position)
                                .after_create(saved)
                                .after_save(saved),
                        ))
                    })
                    .order_column(Parcel::position),
            ))
        }

        fn table(table: Table<Shipment>) -> Table<Shipment> {
            table.columns((TextColumn::new(Shipment::destination),))
        }
    }

    #[halogen::resource(model = Parcel, policy = PackingPolicy, user = User, without_create_page)]
    impl halogen::ResourceHooks for ParcelResource {
        fn form(form: Form<Parcel>) -> Form<Parcel> {
            form.components((TextInput::new(Parcel::label).required(),))
        }

        fn table(table: Table<Parcel>) -> Table<Parcel> {
            table.columns((TextColumn::new(Parcel::label),))
        }
    }

    #[halogen::resource(model = Line, policy = LinePolicy, user = User, without_create_page)]
    impl halogen::ResourceHooks for LineResource {
        fn form(form: Form<Line>) -> Form<Line> {
            form.components((TextInput::new(Line::product).required(),))
        }

        fn table(table: Table<Line>) -> Table<Line> {
            table.columns((TextColumn::new(Line::product),))
        }
    }

    fn create() -> Application {
        let panel = Panel::new(any_user::<User>)
            .renderer::<React>()
            .without_error_notifications()
            .resource::<ShipmentResource>()
            .resource::<ParcelResource>()
            .resource::<LineResource>();
        app::testing::configure(app::configure_with(panel))
            .with_migrations(migrations())
            .with_services(|app| {
                app.instance(SavedLines::default());
            })
            .create()
    }

    #[laravel::test(app = create)]
    async fn a_shipment_keeps_the_keys_and_positions_of_its_parcels_and_lines(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let panel = app.halogen();
        panel.store_raw::<ShipmentResource>(json!({
            "destination": "Hanoi",
            "parcels": [
                {"label":"Desk", "lines":[{"product":"Lamp"}, {"product":"Pen"}, {"product":"Pad"}]},
                {"label":"Books", "lines":[{"product":"Atlas"}]},
                {"label":"Spare", "lines":[{"product":"Ink"}]}
            ]
        })).acting_as(&admin).await.assert_redirect();

        let shipment = Shipment::query().first_or_fail().await?;
        let parcels = shipment.parcels().order_by(Parcel::position).get().await?;
        let [desk, books, spare] = parcels.as_slice() else {
            panic!("three parcels")
        };
        assert_eq!([desk.position, books.position, spare.position], [1, 2, 3]);
        let lines = desk.lines().order_by(Line::position).get().await?;
        let [lamp, pen, pad] = lines.as_slice() else {
            panic!("three desk items")
        };
        assert_eq!([lamp.position, pen.position, pad.position], [1, 2, 3]);
        let atlas = books.lines().first_or_fail().await?;
        let ink = spare.lines().first_or_fail().await?;
        let saved = app.resolve::<SavedLines>().await;
        assert_eq!(
            *saved.records.lock().unwrap(),
            [
                (lamp.id, "Lamp".to_owned(), 1),
                (pen.id, "Pen".to_owned(), 2),
                (pad.id, "Pad".to_owned(), 3),
                (atlas.id, "Atlas".to_owned(), 1),
                (ink.id, "Ink".to_owned(), 1),
            ]
        );

        let repack = |product: &str| {
            panel.update_raw::<ShipmentResource>(shipment.id, json!({
                "destination": "Hue",
                "parcels": [
                    {"id": books.id, "label": "Maps", "lines": [{"id": atlas.id, "product": "Atlas"}]},
                    {"id": desk.id, "label": "Desk", "lines": [
                        {"id": pen.id, "product": "Pencil"}, {"id": lamp.id, "product": product}
                    ]}
                ]
            }))
        };
        saved.records.lock().unwrap().clear();
        repack("Recalled")
            .acting_as(&admin)
            .await
            .assert_status(409);
        assert_eq!(
            *saved.records.lock().unwrap(),
            [
                (pen.id, "Pencil".to_owned(), 1),
                (lamp.id, "Recalled".to_owned(), 2)
            ]
        );
        assert_eq!(
            Shipment::find_or_fail(shipment.id).await?.destination,
            "Hanoi"
        );
        app.assert_database_has(
            "parcels",
            json!({"id":books.id,"label":"Books","position":2}),
        )
        .await;
        app.assert_database_has(
            "lines",
            json!({"id":pen.id,"product":"Pen","position":2}),
        )
        .await;
        app.assert_database_has(
            "lines",
            json!({"id":lamp.id,"product":"Lamp","position":1}),
        )
        .await;

        // Removing Spare would delete Ink, the only line the staff must keep.
        let staff = User::factory().staff().create().await?;
        repack("Lamp").acting_as(&staff).await.assert_forbidden();
        app.assert_model_exists(spare).await;
        app.assert_model_exists(&ink).await;
        app.assert_model_exists(pad).await;
        assert_eq!(
            Shipment::find_or_fail(shipment.id).await?.destination,
            "Hanoi"
        );

        saved.records.lock().unwrap().clear();
        repack("Lamp").acting_as(&admin).await.assert_redirect();
        assert_eq!(
            *saved.records.lock().unwrap(),
            [
                (pen.id, "Pencil".to_owned(), 1),
                (lamp.id, "Lamp".to_owned(), 2)
            ]
        );
        assert_eq!(
            Shipment::find_or_fail(shipment.id).await?.destination,
            "Hue"
        );
        app.assert_database_has(
            "parcels",
            json!({"id":books.id,"label":"Maps","position":1}),
        )
        .await;
        app.assert_database_has("parcels", json!({"id":desk.id,"position":2}))
            .await;
        app.assert_database_has(
            "lines",
            json!({"id":pen.id,"parcel_id":desk.id,"product":"Pencil","position":1}),
        )
        .await;
        app.assert_database_has(
            "lines",
            json!({"id":lamp.id,"parcel_id":desk.id,"position":2}),
        )
        .await;
        app.assert_model_exists(&atlas).await;
        app.assert_model_missing(pad).await;
        app.assert_model_missing(spare).await;
        app.assert_model_missing(&ink).await;
        Ok(())
    }
}
