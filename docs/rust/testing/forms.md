---
title: Test forms
description: Check field states, live patches, relationship option forms and session-bound uploads.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Check the form offered to each role, then submit input to prove the server enforces the same rules. Start with [resource requests](resources.md).

## Assert on the fields

Use typed field assertions after `assert_halogen()`. Check presence, labels, state and validation rules on Create and Edit. A field’s default is a Create concern; its stored state is an Edit concern.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::User;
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
        .assert_halogen();
    page.assert_form_field_exists("sku")
        .assert_form_field_exists("category_id")
        .assert_form_field_visible("featured");
    let sku = page.form_field("sku");
    assert_eq!(sku["required"], true);
    assert_eq!(sku["maxLength"], 32);
    Ok(())
}
```

## Check hidden, disabled and read-only fields

Hidden, disabled and read-only fields have different submission behavior. Test their schema and send a forged value to verify storage. A field excluded by `visible_for` is absent: use `assert_form_field_does_not_exist`, rather than a hidden-field assertion.

## Change a live field

Build `form_state::<R>(input)`, call `set(column, value)`, then authenticate. Add `record(key)` for Edit. `assert_set`, `assert_not_set` and `patch` inspect the returned values and field states; no record is saved.

The endpoint returns `403` for denied writes and `404` for absent hooks, fields or scoped records. It shares the live-validation rate limit. Browser-derived slugs need browser tests because `derive_from` runs there.

## Fetch a relationship select's options

Call `options::<R>(field)` after `search` and read the typed options with `assert_options()`. Related scopes and tenant ownership still apply. Add `record` to the query for an Edit context, and `parent` or repeated `parent[]` for dependent choices.

`filter_options::<R>(filter)` tests relationship filters. Send `values[]` to resolve selected labels. Hidden or uneditable fields return `403`; unsupported fields return `404`.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, User};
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
        .options::<OrderResource>("customer_id")
        .acting_as(&staff)
        .await
        .assert_options();
    assert_eq!(options, [SelectOption::new(mai.id.to_string(), "Mai Pham")]);
    Ok(())
}
```

## Create and edit the related record in place

Load modal forms with `option_form` and `edit_option_form`; save with `create_option` and `update_option`, using the related model’s `FormData`. `assert_option_form()` reads the heading, resource, form, record and selected labels.

These writes use the related resource’s policy, validation and hooks. Success flashes `option.value` and `option.label`. JSON validation failures return `422`; policy denials return `403`, and scoped-out records return `404`.

## Upload a file

Fake the destination disk, upload an attachment, then pass `assert_upload_token()` into the save. Carry the upload response’s cookies: tokens belong to their session and expire after a day. Check the saved path and file existence.

Use dotted paths for repeater or builder files, then place the token inside the submitted item. Anonymous uploads return `401`, denied writes `403`, unknown fields or scoped records `404`, and invalid files `422` on `file`. Tokens from another field and paths not owned by the record fail save validation.

```rust,no_run,test_harness {title="tests/products.rs"}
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

    let uploaded = app
        .halogen()
        .edit_upload::<ProductResource>(
            &product.slug,
            "images",
            Attachment::fake_image("aria.png", 800, 800),
        )
        .acting_as(&admin)
        .await;
    let token = uploaded.assert_upload_token();

    app.halogen()
        .update::<ProductResource>(
            &product.slug,
            FormData::new().set(Product::images, Json(vec![token])),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();

    let images = Product::find_or_fail(product.id)
        .await?
        .images
        .expect("the product's photos");
    assert!(images.0[0].starts_with("products/"), "{:?}", images.0);
    public.assert_exists(&images.0[0]).await;
    Ok(())
}
```

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
