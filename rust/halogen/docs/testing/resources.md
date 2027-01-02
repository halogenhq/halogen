# Testing Resources

Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.

## Introduction

To test a resource, open one of its pages as a user and check what the page shows. After a save, check the database too. This page starts with the list and the form, then covers permissions, exports, pages and widgets.

This test searches the orders for a number, then opens the Edit page of the order that it finds:

```rs title="tests/orders.rs"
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
```

The test names an order by its number, because Shop uses the number in the address. The second order proves that the search leaves something out.

Open a page with `index`, `create`, `show` or `edit`. If you only need its address, use `index_url`, `create_url`, `show_url` or `edit_url`.

Call `resource` on the page to check columns and fields by their names in your model. You may also read any value of the page with `prop`, `equals`, `has`, `has_count` and `missing`. To check which page came back, use `component`, as in `component("Halogen/Resources/Index")`.

Your panel may put a resource in a [cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) that the resource itself doesn't name. In that case, call `in_cluster` before `index`. Then read the page with `resource_at` and its path, such as `website/redirects`.

## Testing the list

### Searching, sorting and filtering

You may combine a search, a sort and filters in one request. Check the order of the rows as well:

```rs title="tests/products.rs"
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
```

The count covers every record that matches, on all pages. If the list has a [count limit](../tables/sorting-and-pagination.md#limiting-the-count), the number isn't exact above that limit. If the list [skips the count](../tables/sorting-and-pagination.md#skipping-the-count), you get the number of rows on this page.

A few filters and sorts have methods of their own:

- `filter_relationship` filters by a related record, and `sort_relationship` sorts by one.
- `filter_named` sets a filter that has its own name instead of a column's.
- `sort_computed` sorts by a [computed column](../tables/index.md). Check that the list has this column with `assert_computed_column_exists`.
- `query` adds anything else to the address, such as `[("page", 2)]`.

The address also takes `tab`, `group`, `page` and `per_page`. To search in one column, add `search_columns[email]`. The labels above a filtered list are in `filterIndicators`.

Some lists [load their rows after the page](../production/performance.md). Call `load_table` before you check these rows. If the page already has its rows, `load_table` returns it unchanged. To prove that the rows do load later, check first that `records` is missing.

### Testing tabs and saved views

This test opens the **Pending** tab. The tab must list a pending order and leave out a shipped one:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pending_tab_holds_pending_orders(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = create!(Order::factory() { status: OrderStatus::Pending }).await?;
    let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

    for (order, count) in [(&pending, 1), (&shipped, 0)] {
        app.halogen()
            .query([("tab", "pending")])
            .search(&order.number)
            .index::<OrderResource>()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .assert_count_table_records(count);
    }
    Ok(())
}
```

You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `save_view` and a `SavedViewChoice`, which has `layout`, `shared` and `as_default`.
- Read it with `saved_view`, or read them all with `saved_views`.
- Change it with `update_view`, and delete it with `delete_view`.
- Check that another user can't see it with `assert_saved_view_missing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.

### Testing the global search

The page about [global search](../resources/global-search.md#testing-global-search) has a test that finds a record. Send a search with `global_search`, and read the answer with `assert_global_search`. Then check the results:

- Check that a resource found something with `assert_global_search_group`, or nothing with `assert_global_search_group_missing`.
- Check a single record with `assert_global_search_result` or `assert_global_search_result_missing`.
- Check which page a result opens with `assert_global_search_result_url`.

### Testing an editable column

A cell saves without the form, so test who may change it. In Shop, staff can't feature a product:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_can_not_feature_a_product(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::featured, true)
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

If the list sends the version of each record, pass it on with `versions`. Without one, the kit writes over any version. To test [reordering](../tables/reordering.md), call `reorder` with the keys in their new order. For a [tree](../tables/tree.md#testing-a-move), call `move_record` with the record's new parent.

### Testing rows from another source

If your table reads its rows from [another source](../tables/custom-data.md), that source sorts them. Rows with equal values must always come in the same order, or a row may show up on two pages:

```rs title="tests/late_parcels.rs"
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
        Ok(SourcePage::new(rows).total(total))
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
        let mut query = SourceQuery::default();
        query.sort = vec![
            ("days_late", SortDirection::Desc),
            ("tracking", SortDirection::Asc),
        ];
        query.page = page;
        query.per_page = 2;
        let rows = report.records(&query, &staff).await?.rows;
        tracking.extend(rows.into_iter().map(|row| row.tracking));
    }
    assert_eq!(tracking, ["1Z-A", "1Z-C", "1Z-D"]);
    Ok(())
}
```

## Testing a form

### Creating, editing and deleting

Read the record again after each save. Start an edit from `submitted`, which holds everything that the open form would send. Shop's test adds, renames and deletes a customer:

```rs title="tests/customers.rs"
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
```

To send values that your form doesn't have, use `store_raw` or `update_raw`. Use them to test a request that somebody wrote by hand.

You may want to test a few other saves:

- To save and create another record, call `query([("_another", 1)])` before `store`.
- To save one section of the form, call `query([("_section", 1)])` before `update`.
- To click a [button of the form](../resources/drafts-and-publishing.md), call `query([("_button", "publish")])` before `store` or `update`.
- For a form that saves itself, use `autosave`. This save shows no message.

Some resources have [no pages of their own](../resources/listing-records.md), and open their forms over the list. Open the list with `?edit=<key>` or `?create=1`, and read the form in `recordModal`:

```rs title="tests/categories.rs"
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
```

### Testing validation

If a request asks for JSON, wrong values answer `422`. The form in the browser works differently: it goes back to its page and shows a message on each field. To test this, send the form from its page with `submitted_from`, then open the page again:

```rs title="tests/customers.rs"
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
```

If the save must succeed, check the page with `assert_has_no_form_errors`. If you expect a `422`, name the wrong fields with `assert_halogen_invalid`.

To check the values without saving them, add `precognitive`. To check only some fields, use `precognitive_only`, as in `precognitive_only([Customer::email])`. Then read the errors with `assert_precognition_invalid`. If you link records in a relation manager, use `assert_precognition_link_invalid` instead.

### Testing the fields

You may check that a form has a field, and read its settings:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sku_is_required_and_short(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let page = app
        .halogen()
        .create::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ProductResource>();
    page.assert_form_field_exists(Product::sku)
        .assert_form_field_exists(Product::category_id)
        .assert_form_field_visible(Product::featured);
    let sku = page.form_field(Product::sku);
    assert_eq!(sku["required"], true);
    assert_eq!(sku["maxLength"], 32);
    Ok(())
}
```

Each state of a field has its own check:

- **Missing:** the browser never receives the field. Use `assert_form_field_does_not_exist` to check that a role can't read it.
- **Hidden:** the browser receives the field but doesn't show it. Use `assert_form_field_hidden`, or `assert_form_field_visible` for a field that shows.
- **Disabled:** the field shows, but the form doesn't send it. Use `assert_form_field_disabled` or `assert_form_field_enabled`.
- **Read-only:** the user can't change the field. Use `assert_form_field_read_only`.

Name a field inside another one with `FieldPath`. Use `item` for a list and `block` for a builder. For a related record, use `related`, `relationship` or `related_value`.

### Testing a field that changes others

This test chooses a customer, and checks that the form fills in the country:

```rs title="tests/orders.rs"
use app::admin::resources::CustomerResource;
use app::models::{Customer, DatabaseNotification, Order, User};
use app::policies::AdminPolicy;
use forms::expressions::live_fields::run_hook_field_changes::OrderResource;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;

/// The shop's panel with the page's orders, whose customer fills the shipping
/// country.
/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_live_customer() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_live_customer)]
async fn the_customer_fills_the_country(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .form_state::<OrderResource>(FormData::new().set(Order::number, "10264"))
        .set(Order::customer_id, customer.id)
        .acting_as(&staff)
        .await
        .assert_set(Order::shipping_country, customer.country.clone());
    Ok(())
}
```

If the field is inside a list, a block or a related record, use `set_item`, `set_block_item` or `set_related`. Check that a field stays as it was with `assert_not_set`. To read all the changes, use `patch`.

To test the Edit form, add `record` with the key. For the form of an action, use `action_form_state`, `bulk_action_form_state`, `resource_action_form_state` or `page_action_form_state`. For the form of a page, use `page_form_state`.

### Testing the choices of a select

Search a [relationship select](../forms/relationship-select.md) as the user who sees it. This test finds a customer by name:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::schema::SelectOption;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_customer_select_finds_a_customer_by_name(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let mai = create!(Customer::factory() { name: "Mai Pham" }).await?;
    create!(Customer::factory() { name: "Sam Rivera" }).await?;

    let options = app
        .halogen()
        .search("mai")
        .options::<OrderResource>(Order::customer_id)
        .acting_as(&staff)
        .await
        .assert_options();
    assert_eq!(options, [SelectOption::new(mai.id.to_string(), "Mai Pham")]);
    Ok(())
}
```

You may add these to the address:

- `values[]` reads the labels of records that are already chosen.
- `parent` sends the value of the field that the choices depend on. If that field holds several values, repeat `parent[]` for each.
- `record` names the record that you edit.

If the choices load page by page, read the answer with `assert_option_page`.

Selects in other places have their own methods:

- A filter has `filter_options`, and a select in a [filter's form](../tables/filters.md#schema) has `filter_field_options`. An editable column has `column_options`.
- An action has `action_options`, `bulk_action_options`, `resource_action_options` or `page_action_options`.
- A page has `page_options`, a record page has `record_page_options` and a dashboard filter has `dashboard_options`.
- A select that opens a table has `select_table`. Read its rows with `assert_select_table`.

If the select can create a record, open its form with `option_form` and read it with `assert_option_form`. Save the form with `create_option`, then check `option.value` and `option.label` in the flash. To edit a choice, use `edit_option_form` and `update_option`.

### Testing an upload

An upload answers with a token, and the form then sends this token in place of the file. Keep the cookies of the upload for the save:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_adds_a_photo_to_a_product(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    let edit = app
        .halogen()
        .edit::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ProductResource>();
    let uploaded = app
        .halogen()
        .edit_upload::<ProductResource>(
            &product.slug,
            Product::images,
            Attachment::fake_image("aria.png", 800, 800),
        )
        .acting_as(&admin)
        .await;
    let token = uploaded.assert_upload_token();

    app.halogen()
        .update::<ProductResource>(
            &product.slug,
            edit.submitted().set(Product::images, Json(vec![token])),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");

    let images = Product::find_or_fail(product.id)
        .await?
        .images
        .expect("the product's photos");
    assert!(images.0[0].starts_with("products/"), "{:?}", images.0);
    public.assert_exists(&images.0[0]).await;
    Ok(())
}
```

Check that the file is on its disk, as this test does. The token alone doesn't prove that the file was kept.

Use `upload` for the Create form and `edit_upload` for the Edit form. An action has `action_upload`, a page has `page_upload` and a record page has `record_page_upload`. If the panel must refuse the file, check this with `assert_upload_invalid`.

### Testing a stale save

Two people may edit the same order at once. To test this, keep `record.$version` from the first page, change the order, then save with that version, using `version` on the form data:

```rs title="tests/orders.rs"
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
```

The save must write nothing. The values that the other person saved are in `conflict.theirs`. Without a version, the kit saves over any version, as `If-Match: *` does.

### Filling the form from a link

A link may open the Create page with some values already filled in. Check the customer that the form starts with:

```rs title="tests/orders.rs"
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
```

## Testing the View page

Check the values that the page shows, and the buttons in its header:

```rs title="tests/orders.rs"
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
```

If only some roles may see a value, open the page as a role that may not. Check that the value is gone with `assert_infolist_entry_hidden`.

A section that loads later isn't on the page yet. Load it with `reload_only`, and put `lazyEntries` before its name, as in `reload_only(&["lazyEntries.activity"])`. Its values are then in `lazyEntries.activity.values`.

If an entry isn't a column of the model, name it with `EntryName`. Use `relationship` for a related record, `computed` for a value of your own and `related_value` for a related value.

## Testing related records

A [relation manager](../resources/managing-relationships.md) shows the related records under a record. This test adds a product to an order, then reads the order's lines:

```rs title="tests/orders.rs"
use app::admin::relation_managers::ItemsRelationManager;
use app::admin::resources::OrderResource;
use app::models::{Order, OrderItem, Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_add_a_product_to_an_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let product = Product::factory().create().await?;
    let items = app
        .halogen()
        .relation_manager::<OrderResource, ItemsRelationManager>(&order.number);

    items
        .store(
            FormData::new()
                .set(OrderItem::product_id, product.id)
                .set(OrderItem::quantity, 2)
                .set(OrderItem::unit_price, product.price.clone()),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();

    items
        .page()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals(&format!("{}.records.total", items.prop()), 1)
        .equals(&format!("{}.records.data.0.quantity", items.prop()), 2);
    Ok(())
}
```

The same helper tests the rest of the table:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `view`, `edit` and `update`.
- Load only the table again with `reload`. Pass it the panel's `asset_version`, and read the answer with `assert_halogen_partial_reload`.
- Run an action with `call_action` or `call_bulk_action`.
- Link records with `link`, or with `attach` if the link has values of its own.
- Find the records that a user may link with `linkable` or `linkable_table`.

For the form and the files of the table, it also has `options`, `select_table`, `form_state`, `export`, `export_with` and `import`. For the form of an action, use `action_form_state`, `action_options`, `bulk_action_form_state` or `bulk_action_options`.

For a [nested resource](../resources/nested-resources.md), call `under` with the parent's key. Then try a record of another parent, which must answer `404`.

## Testing permissions

First check what the page offers, then send the request that it doesn't offer. The second half matters most, because a hidden button protects nothing by itself:

```rs title="tests/products.rs"
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_read_the_catalog_and_change_nothing(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = create!(Product::factory() { name: "Cedar bedside lamp" }).await?;
    let panel = app.halogen();
    let products = panel.index_url::<ProductResource>();

    panel
        .clone()
        .search("Cedar")
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&product.slug])
        .equals("canCreate", false);
    panel
        .edit::<ProductResource>(&product.slug)
        .acting_as(&staff)
        .await
        .assert_forbidden();

    let renamed = FormData::new().set(Product::name, "Renamed");
    panel
        .update::<ProductResource>(&product.slug, renamed)
        .acting_as(&staff)
        .from(&products)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Only an admin changes the catalog.");
    assert_eq!(Product::find_or_fail(product.id).await?.name, product.name);
    Ok(())
}
```

To check a single row, use `assert_record_allowed` and `assert_record_forbidden` with an ability, such as `delete`.

### Comparing what each role sees

You may keep the fields, columns and actions that a role sees in a file. If they change, the test fails, so nobody shows a field to a role by mistake:

```rs title="tests/schema_snapshots.rs"
use app::admin::resources::OrderResource;
use app::models::{Role, User};
use halogen::testing::assert_schema_snapshot;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_orders(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    assert_schema_snapshot::<OrderResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn staff_see_the_orders(_app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    assert_schema_snapshot::<OrderResource>(&staff, Role::Staff).await
}
```

The first run writes the file in `tests/snapshots` and passes. Commit it with the test, because a missing file fails wherever `CI` is set. After a change, the test writes the file again and fails once. Read the difference before you commit it.

The file describes the form and the table, but holds no records. It leaves out the choices of a relationship filter. Dates, secrets and defaults that depend on the user are replaced with a placeholder. To test the values themselves, send a request.

## Testing exports and imports

### Testing an export

Read the rows of the file and check them. Set the columns and records that the user picks with an `ExportChoice`:

```rs title="tests/exports.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::ExportChoice;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pending_orders_export_alone(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;
    let panel = app.halogen();

    let rows = panel
        .clone()
        // The seed's orders wait on the tab too, so the search keeps this one.
        .query([("tab", "pending"), ("search", pending.number.as_str())])
        .export_rows::<OrderResource>(&staff)
        .await?;
    assert_eq!(rows.len(), 2, "the header and one order");
    assert!(
        rows[1]
            .iter()
            .any(|cell| cell == &format!("#{}", pending.number))
    );

    let choice = ExportChoice::new()
        .columns(["number"])
        .keys([shipped.number.as_str()]);
    let rows = panel
        .export_rows_with::<OrderResource>(&staff, choice)
        .await?;
    assert_eq!(rows[1], [format!("#{}", shipped.number)]);
    Ok(())
}
```

The search and the filters of `app.halogen()` apply to the export too. If the dialog offers formats or options, set them with `format` and `options` on the `ExportChoice`. To test the download itself, use `export` or `export_with`.

### Testing an export in the queue

A large export runs [in the queue](../production/queues-and-files.md). Its first job, the plan, chooses the records and queues the jobs that write them. Fake the queue and start the export, then follow these steps:

1. Run the job that `queued_export_plan` returns.
2. Check how many jobs the plan queued with `assert_export_queued`.
3. Run the jobs that `queued_export` returns. Then call `then` on its callback if they succeeded, or `catch` if one failed.
4. Run the job that `queued_export_finish` returns.

### Testing a format of your own

If a plugin of yours exports to [a file format of its own](../resources/exporting.md#writing-your-own-format), you may use a fake format in your tests. Create it with an ID and a file extension, as in `FakeExportFormat::new("json-lines", "jsonl")`. Then add it to the formats of the export.

After an export, check the columns and the number of rows with `assert_wrote`. If the export must write no file, use `assert_nothing_written`.

### Testing an import

Test a single row first, which needs no file. Include a row that must be refused, and check the reason:

```rs title="tests/imports.rs"
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use halogen::testing::{ImportMapping, ImportOutcome};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_adds_its_customers(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let panel = app.halogen();
    let mapping = || ImportMapping::new().column(Customer::name, "Full name");

    let added = panel
        .import_row::<CustomerResource>(
            &staff,
            [
                ("Full name", "Mai Pham"),
                ("Email", "mai@example.com"),
                ("Country", "Vietnam"),
            ],
            mapping(),
        )
        .await?;
    assert_eq!(added, ImportOutcome::Imported);

    let refused = panel
        .import_row::<CustomerResource>(
            &staff,
            [
                ("Full name", "Sam Rivera"),
                ("Email", "not an address"),
                ("Country", "Canada"),
            ],
            mapping(),
        )
        .await?;
    assert_eq!(
        refused,
        ImportOutcome::Failed(
            "The email field must be a valid email address.".into()
        )
    );
    Ok(())
}
```

If the import has options of its own, pass them with `options` on the `ImportMapping`.

Then send a whole file once:

```rs title="tests/imports.rs"
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let sheet = "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n";

    app.halogen()
        .import::<CustomerResource>(
            sheet,
            ImportMapping::new().column(Customer::name, "Full name"),
        )
        .acting_as(&staff)
        .from("/admin/customers")
        .follow_redirects()
        .await
        .assert_halogen()
        .equals("queuedRuns.0.notification.title", "Import finished");
    let mai = Customer::query()
        .filter(Customer::email.eq("mai@example.com"))
        .first()
        .await?
        .expect("Mai is imported");
    assert_eq!(mai.country, "Vietnam");
    Ok(())
}
```

An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in your test with `run_import_workflow`. The workflow stops each time it waits for its jobs, and your test continues it:

1. Before you start the workflow, give the step `dispatch batch 0` an ID with `with_step`. This ID stands in for the jobs of the first rows.
2. Check that the import waits for these jobs with `assert_waiting_for`. Pass it the `batch_token(0)` of the import.
3. Continue with `resume` and the same token, then check the end with `assert_completed`.

## Testing pages and widgets

### Testing the dashboard

Widgets load their numbers after the page. This test loads them, and compares the counts before and after three orders:

```rs title="tests/dashboard.rs"
use app::admin::dashboard::ShopDashboard;
use app::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_counts_the_months_orders_by_status(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let before = app
        .halogen()
        .page::<ShopDashboard>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .widget_data::<OrdersByStatus>()
        .await;
    Order::factory().count(2).create().await?;
    create!(Order::factory() { status: OrderStatus::Cancelled }).await?;

    let home = app
        .halogen()
        .page::<ShopDashboard>()
        .acting_as(&staff)
        .await
        .assert_halogen();
    home.component("Halogen/Dashboard")
        .equals("dashboard.url", "/admin")
        .assert_widget_visible::<ShopOverview>()
        .assert_widget_visible::<RevenuePerWeek>();

    let overview = home.widget_data::<ShopOverview>().await;
    assert_eq!(overview.stats[0].label, "Revenue");

    let statuses = home.widget_data::<OrdersByStatus>().await;
    assert_eq!(statuses.labels[0], "Pending");
    // The seed's orders count too, so the test compares the counts with the ones
    // before.
    let added: Vec<f64> = statuses.datasets[0]
        .data
        .iter()
        .zip(&before.datasets[0].data)
        .map(|(after, before)| after - before)
        .collect();
    assert_eq!(added, [2.0, 0.0, 0.0, 0.0, 1.0]);
    Ok(())
}
```

If a role may not see a widget, check this with `assert_widget_hidden`. If the dashboard has filters, their values are in `filters`, and the labels of the chosen records are in `optionLabels`. Wrong values are in `filterErrors`.

### Testing a page with a form

This test sends the profile page without a name, and finds the message on the field:

```rs title="tests/profile.rs"
use app::admin::pages::{Profile, ProfilePage};
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_empty_name_goes_back_to_its_field(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let panel = app.halogen();

    let refused = panel
        .submit::<ProfilePage>(
            FormData::new()
                .set(Profile::name, "")
                .set(Profile::email, staff.email.as_str()),
        )
        .submitted_from(&panel.page_url::<ProfilePage>())
        .acting_as(&staff)
        .await;
    refused.assert_redirect_back_with_errors(&["name"]);

    panel
        .page::<ProfilePage>()
        .acting_as(&staff)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .schema_page::<ProfilePage>()
        .assert_has_form_errors([Profile::name])
        .assert_not_notified();
    Ok(())
}
```

You may also check these values of the page:

- `page.submit` is true if the page has a form to save.
- `page.submitDenial` holds the reason if this user may not save it.
- `subNavigation` holds the links to the other pages of a record or a cluster.

Check that you opened the right page with `schema_page`. If your panel gave the page another address, use `schema_page_at` with that address.

Open a [record page](../resources/record-pages.md) with `record_page`, and save it with `submit_record_page`. The page also has its record in `record`.

### Testing a render hook

If a [render hook](../customization/render-hooks.md) computes its values on each request, check them with `assert_render_hook_props`. It compares the values with the schema file of the component.

## Available methods

| Option | Method | Does |
|---|---|---|
| Open a page | `index`, `create`, `show`, `edit` | Open a page of the resource. |
| Address | `index_url`, `create_url`, `show_url`, `edit_url`, `page_url` | Get the address of a page. |
| Read a page | `resource`, `resource_at`, `schema_page`, `schema_page_at`, `component` | Check the page by your model's fields. |
| Page values | `prop`, `equals`, `has`, `has_count`, `missing`, `flash` | Check any value of the page. |
| List query | `search`, `sort`, `sort_relationship`, `sort_computed`, `filter`, `filter_relationship`, `filter_named`, `query` | Search, sort and filter the list. |
| Lens, parent | `lens`, `under`, `in_cluster` | Open a lens, a nested resource or a cluster. |
| Global search | `global_search`, `assert_global_search`, `assert_global_search_group`, `assert_global_search_group_missing`, `assert_global_search_result`, `assert_global_search_result_missing`, `assert_global_search_result_url` | Search the whole panel. |
| Rows | `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records` | Check the rows and how many match. |
| Columns, filters | `assert_table_column_exists`, `assert_computed_column_exists`, `assert_table_filter_exists` | Check what the list has. |
| Late rows | `load_table`, `reload_only` | Load what the page leaves for later. |
| Saved views | `save_view`, `update_view`, `delete_view`, `saved_view`, `saved_views`, `assert_saved_view_missing` | Test a saved view. |
| Cells, order | `update_column`, `reorder`, `move_record`, `versions` | Change a cell, the order of the rows or a row's place in a tree. |
| Save | `store`, `update`, `store_raw`, `update_raw`, `autosave` | Save a record. |
| Form values | `submitted`, `submitted_from` | Send the form as the browser does. |
| Errors | `assert_has_form_errors`, `assert_has_no_form_errors`, `assert_halogen_invalid` | Check the messages on the form. |
| Check without saving | `precognitive`, `precognitive_only`, `assert_precognition_invalid`, `assert_precognition_link_invalid` | Validate and save nothing. |
| Field | `form_field`, `assert_form_field_exists`, `assert_form_field_does_not_exist` | Read a field, or check that it's there. |
| Field state | `assert_form_field_visible`, `assert_form_field_hidden`, `assert_form_field_enabled`, `assert_form_field_disabled`, `assert_form_field_read_only` | Check how a field shows. |
| Field path | `FieldPath` | Name a field inside another. |
| Change a field | `form_state`, `set`, `set_item`, `set_block_item`, `set_related`, `record` | Change a field that updates others. |
| Field changes | `patch`, `assert_set`, `assert_not_set` | Check what the change filled. |
| Choices | `options`, `filter_options`, `filter_field_options`, `column_options`, `assert_options`, `assert_option_page`, `select_table` | Read the choices of a select. |
| Create a choice | `option_form`, `create_option`, `edit_option_form`, `update_option` | Create or edit a choice. |
| Upload | `upload`, `edit_upload`, `action_upload`, `page_upload`, `record_page_upload`, `assert_upload_invalid` | Send a file. |
| View page | `assert_infolist_entry_exists`, `assert_infolist_entry_hidden`, `assert_infolist_entry_state` | Check a value on the View page. |
| Entry name | `EntryName` | Name an entry that isn't a column. |
| Related records | `relation_manager` | Test a relation manager. |
| Row permissions | `assert_record_allowed`, `assert_record_forbidden` | Check what the user may do with a row. |

| Snapshot | `assert_schema_snapshot` | Compare what a role sees with a file. |
| Export | `export`, `export_with`, `export_rows`, `export_rows_with` | Test an export. |
| Queued export | `assert_export_queued`, `queued_export_plan`, `queued_export`, `queued_export_finish` | Test an export in the queue. |
| Export format | `FakeExportFormat`, `assert_wrote`, `assert_nothing_written` | Stand in for your own format. |
| Import | `import`, `import_row` | Test an import. |
| Import workflow | `run_import_workflow` | Run a durable import, up to its next jobs. |
| Pages | `page`, `submit`, `record_page`, `submit_record_page` | Open and save a page. |
| Widgets | `widget_data`, `assert_widget_visible`, `assert_widget_hidden` | Check a widget. |
| Render hook | `assert_render_hook_props` | Check the values of a render hook. |
