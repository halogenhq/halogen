---
title: Test forms
description: Check initial field states and test live changes, relationship options, option forms and uploads.
type: how-to
related:
  - testing/resources
  - forms/field-basics
  - forms/live-fields
  - forms/file-upload
prerequisites:
  - testing
  - forms
---

Check the fields a user receives, the responses to live changes, and the files and relationship values a form accepts.

Before you start: [Test resource pages and writes](resources.md) to open forms and assert on their saves.

## Assert on the fields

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

`assert_form_field_exists` searches the form, including nested layouts. `form_field(name)` returns the field's schema so you can inspect options such as `required` and `maxLength`. Builder options use their [schema names](../reference/schema.md) in these props.

## Check hidden, disabled and read-only fields

Use the state assertion that matches what you need to prove:

| Assertion | Checks |
|---|---|
| `assert_form_field_hidden`, `assert_form_field_visible` | Initial visibility |
| `assert_form_field_disabled`, `assert_form_field_enabled` | Initial disabled state |
| `assert_form_field_read_only` | Read-only state from the field, field authorization or a locked form |
| `assert_form_field_does_not_exist` | Absence from the delivered schema |

The state assertions evaluate operation rules and conditions over the form's initial values. Edit and View pages use the record; create pages use defaults. A list uses the create operation unless a simple resource's edit modal is open. The assertions treat hidden, disabled and read-only fields as absent when evaluating other fields' conditions. For hidden fields configured to retain submitted values, also test the resulting submission.

A field excluded by [`visible_for`](../forms/field-authorization.md) is absent, so assert that it does not exist. It cannot pass a hidden-field assertion, which requires the field to be present. Test every role whose field access differs.

## Change a live field

`form_state::<R>(input)` builds a [live-field request](../forms/live-fields.md) from the form's current `FormData`. Call `set(column, value)` for the changed field and `acting_as(&user)` to authenticate. Add `record(key)` for an edit form; otherwise the request uses create context. The request authorizes like a save but persists nothing.

For a hook on `Product::name` that sets `Product::slug`, send `form_state::<ProductResource>(FormData::new()).set(Product::name, "Aria headphones")` and check `assert_set(Product::slug, "aria-headphones")` on its response. Configure the `after_state_updated` hook first. Shop's `derive_from` slug is computed in the browser and needs a [browser test](browser-tests.md).

The awaited `FormStateResponse` provides `assert_set`, `assert_not_set` and `patch`. The patch includes changed values and touched fields' options, visibility, required and disabled states. It dereferences to `TestResponse` for HTTP assertions: unauthorized changes return `403`; missing fields, fields without a hook and out-of-scope records return `404`. Live changes share the form's live-validation rate limit.

## Fetch a relationship select's options

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, User};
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
        .json();
    assert_eq!(
        options,
        json!([{ "value": mai.id.to_string(), "label": "Mai Pham" }])
    );
    Ok(())
}
```

`options::<R>(field)` fetches a select's JSON `value` and `label` pairs, narrowed by `search`. Options use the related resource's query scope and [tenant](tenancy.md). For an edit form, add `query([("record", key)])`; a select configured to [ignore its record](../forms/relationship-select.md) excludes it.

Dependent selects send `parent` or repeated `parent[]` values. Hidden or uneditable fields return `403`; fields with no option source return `404`. `filter_options::<R>(filter)` fetches relationship-filter choices. Add `query([("values[]", key)])` to resolve labels for selected keys.

## Create and edit the related record in place

A select configured with [`create_option_form()` or `edit_option_form()`](../forms/relationship-select.md) exposes these modal requests:

| Helper | Purpose |
|---|---|
| `option_form::<R>(field)` | Load the create form |
| `create_option::<R, N>(field, input)` | Create a related record from `FormData<N>` |
| `edit_option_form::<R>(field, key)` | Load the selected record's edit form |
| `update_option::<R, N>(field, key, input)` | Save the selected record |

Form responses contain `heading`, `resource` and `form`. Edit responses also contain `record`, `recordKey` and `optionLabels`. Saves use the related resource's authorization, validation and hooks, then flash the saved `option.value` and `option.label` to the originating page.

Check `createOptionForm` and `editOptionForm` on the select's schema to see which buttons it offers. Requests require an editable select and the related resource's `view_any` plus `create` or `update` ability. Denials return `403`; out-of-scope records return `404`.

## Upload a file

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
        .post("/admin/uploads")
        .acting_as(&admin)
        .header("accept", "application/json")
        .form([
            ("resource", "products"),
            ("field", "images"),
            ("record", product.slug.as_str()),
        ])
        .attach("file", Attachment::fake_image("aria.png", 800, 800))
        .await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();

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

A [file upload](../forms/file-upload.md) first posts multipart data to `{panel}/uploads`, identifying the resource, field and optional edit record. The save then submits the returned token. Carry cookies from the upload response: its token belongs to that session and expires after a day. `storage::fake(disk)` keeps files in memory for `assert_exists`; edit pages expose preview URLs under `fileUrls`.

Use a dotted field path for an upload inside a [repeater](../forms/repeater.md) or [builder](../forms/builder.md): `lines.photo` or `sections.banner.image`. Put the token in the item's field when saving. Validation errors identify the item, such as `lines.1.photo`.

Unauthenticated uploads return `401`. Unknown file fields and out-of-scope records return `404`; denied create or update access returns `403`. Files that violate field rules return `422` on `file`. Saving a token issued for another field, or a stored path the record does not own, fails validation on the field.

## See also

- Reference: [Field basics](../forms/field-basics.md)
- Guide: [Make a field live](../forms/live-fields.md)
- Reference: [FileUpload](../forms/file-upload.md)
- Guide: [Test resource pages and writes](resources.md)
