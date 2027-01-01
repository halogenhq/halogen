//! Samples for docs/testing/resources.md.

mod authorization;
mod exports_and_imports;
mod forms;
mod pages_and_widgets;
mod relation_managers;
mod tables;

mod open_page {
    //#region test-and-deploy/test-resources/1
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderStatus, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_team_finds_an_order_by_its_number(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { number: "87301" }).await?;
        let other = create!(Order::factory() { number: "20417" }).await?;
        let panel = app.halogen();

        panel
            .clone()
            .search("87301")
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .assert_table_column_exists(Order::number)
            .assert_count_table_records(1)
            .assert_can_see_table_records([&order.number])
            .assert_can_not_see_table_records([&other.number]);

        panel
            .edit::<OrderResource>(&order.number)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .component("Halogen/Resources/Edit")
            .assert_form_field_exists(Order::number)
            .equals("record.status", OrderStatus::Pending);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/1
}

mod create_save_delete_record {
    //#region test-and-deploy/test-resources/3
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::action::DeleteAction;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_admin_adds_renames_and_deletes_a_customer(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let panel = app.halogen();

        panel
            .store::<CustomerResource>(
                FormData::new()
                    .set(Customer::name, "Mai Pham")
                    .set(Customer::email, "mai@example.com")
                    .set(Customer::country, "Vietnam"),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        let mai = Customer::query()
            .filter(Customer::email.eq("mai@example.com"))
            .first()
            .await?
            .expect("Mai is a customer");

        let edit = panel
            .edit::<CustomerResource>(mai.id)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<CustomerResource>();
        panel
            .update::<CustomerResource>(
                mai.id,
                edit.submitted().set(Customer::name, "Mai Pham Thi"),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_to(panel.edit_url::<CustomerResource>(mai.id));
        assert_eq!(Customer::find_or_fail(mai.id).await?.name, "Mai Pham Thi");

        panel
            .call_action::<CustomerResource, DeleteAction>(mai.id, ())
            .acting_as(&admin)
            .await
            .assert_redirect_to(panel.index_url::<CustomerResource>());
        assert!(Customer::find(mai.id).await?.is_none());
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/3
}

mod save_simple_resources_modal {
    //#region test-and-deploy/test-resources/4
    use app::admin::resources::CategoryResource;
    use app::models::{Category, User};
    use halogen::Status;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_admin_renames_a_category_in_the_lists_modal(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let turntables =
            create!(Category::factory() { name: "Turntables", slug: "turntables" })
                .await?;
        let panel = app.halogen();
        assert_eq!(
            panel.edit_url::<CategoryResource>(turntables.id),
            format!("/admin/categories?edit={}", turntables.id)
        );

        panel
            .edit::<CategoryResource>(turntables.id)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index")
            .equals("recordModal.record.name", "Turntables");

        panel
            .update::<CategoryResource>(
                turntables.id,
                FormData::new()
                    .set(Category::name, "Record players")
                    .set(Category::slug, "record-players"),
            )
            .acting_as(&admin)
            .from(&panel.index_url::<CategoryResource>())
            .follow_redirects()
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index")
            .assert_notified(Status::Success, "Category saved");
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/4
}

mod check_validation_errors {
    //#region test-and-deploy/test-resources/5
    use app::admin::resources::CustomerResource;
    use app::models::{Customer, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_customer_needs_an_email_address(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let panel = app.halogen();
        let nameless = || {
            FormData::new()
                .set(Customer::name, "Mai Pham")
                .set(Customer::email, "")
        };

        panel
            .store::<CustomerResource>(nameless())
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["email"]);

        let rejected = panel
            .store::<CustomerResource>(nameless())
            .acting_as(&staff)
            .submitted_from(&panel.create_url::<CustomerResource>())
            .await;
        rejected.assert_redirect_back_with_errors(&["email"]);

        panel
            .create::<CustomerResource>()
            .acting_as(&staff)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .resource::<CustomerResource>()
            .assert_has_form_errors([Customer::email])
            .assert_not_notified();
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/5
}

mod catch_stale_save {
    //#region test-and-deploy/test-resources/6
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_save_over_a_newer_order_writes_nothing(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { shipping_country: "Vietnam" }).await?;
        let panel = app.halogen();

        let opened = panel
            .edit::<OrderResource>(&order.number)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .prop("record.$version")
            .and_then(|version| version.as_str())
            .expect("the order's version")
            .to_owned();
        order.clone().update().shipping_country("Japan").await?;

        let mine = FormData::new()
            .set(Order::shipping_country, "Thailand")
            .version(opened);
        panel
            .update::<OrderResource>(&order.number, mine)
            .acting_as(&staff)
            .from(&panel.edit_url::<OrderResource>(&order.number))
            .follow_redirects()
            .await
            .assert_halogen()
            .flash("conflict.theirs.shipping_country", "Japan");
        let saved = Order::find_or_fail(order.id).await?;
        assert_eq!(saved.shipping_country, "Japan");
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/6
}

mod test_view_page {
    //#region test-and-deploy/test-resources/7
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::action::EditAction;
    use halogen::testing::prelude::*;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_view_page_reads_the_order(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = create!(Order::factory() { number: "87701", notes: None }).await?;

        app.halogen()
            .show::<OrderResource>(&order.number)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>()
            .component("Halogen/Resources/View")
            .assert_infolist_entry_state(Order::number, "87701")
            .assert_infolist_entry_exists(Order::shipped_at)
            .assert_header_action_visible::<EditAction>();
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/7
}

mod open_create_page_values {
    //#region test-and-deploy/test-resources/8
    use app::admin::resources::OrderResource;
    use app::models::{Customer, Order, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn an_order_taken_from_a_customer_starts_with_them(
        app: Application,
    ) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let customer = Customer::factory().create().await?;

        let url = app
            .halogen::<User>()
            .scope(async || {
                OrderResource::create_url_with(|data| {
                    data.insert(Order::customer_id, customer.id)
                })
            })
            .await?;
        let page = app
            .get(&url)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>();
        assert_eq!(page.form_field(Order::customer_id)["default"], customer.id);
        Ok(())
    }
    //#endregion test-and-deploy/test-resources/8
}
