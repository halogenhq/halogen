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

Check the fields that a user receives, the answers to live changes, and the files and relationship values that a form accepts.

Before you start: [Test resource pages and writes](resources.md) opens forms and asserts on their saves.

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

`assert_form_field_exists` searches the whole form, nested layouts included. `form_field(name)` returns the field's schema, so you can inspect options such as `required` and `maxLength`. Builder options take their [schema names](../reference/schema.md) in these props.

## Check hidden, disabled and read-only fields

Use the state assertion that matches what you need to prove:

| Assertion | Checks |
|---|---|
| `assert_form_field_hidden`, `assert_form_field_visible` | The initial visibility |
| `assert_form_field_disabled`, `assert_form_field_enabled` | The initial disabled state |
| `assert_form_field_read_only` | The read-only state, from the field, the field's authorization or a locked form |
| `assert_form_field_does_not_exist` | The field's absence from the delivered schema |

The state assertions evaluate the operation's rules and the conditions over the form's initial values. Edit and View pages take the record; create pages take the defaults. A list takes the create operation unless a simple resource's edit modal is open. The assertions count hidden, disabled and read-only fields as absent when they evaluate other fields' conditions. For a hidden field that keeps its submitted value, test the submission too.

A field that [`visible_for`](../forms/field-authorization.md) leaves out is absent, so assert that it doesn't exist. It can't pass a hidden-field assertion, which needs the field to be present. Test every role whose access to the field differs.

## Change a live field

`form_state::<R>(input)` builds a [live field's request](../forms/live-fields.md) from the form's current `FormData`. Call `set(column, value)` for the changed field and `acting_as(&user)` to authenticate. Add `record(key)` for an edit form; otherwise the request takes the create context. The request authorizes as a save does but persists nothing.

For a hook on `Product::name` that sets `Product::slug`, send `form_state::<ProductResource>(FormData::new()).set(Product::name, "Aria headphones")` and check `assert_set(Product::slug, "aria-headphones")` on its answer. Configure the `after_state_updated` hook first. Shop's `derive_from` slug is computed in the browser and needs a [browser test](browser-tests.md).

The awaited `FormStateResponse` gives `assert_set`, `assert_not_set` and `patch`. The patch holds the changed values and the touched fields' options, visibility, required and disabled states. It dereferences to `TestResponse` for HTTP assertions: an unauthorized change answers `403`; a missing field, a field without a hook and a record outside the scope answer `404`. Live changes share the form's live validation's rate limit.

## Fetch a relationship select's options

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

`options::<R>(field)` fetches a select's options, narrowed by `search`, and `assert_options()` reads them as the contract's `SelectOption`s: each a `value` and a `label`, with the `description`, `icon`, `image` or `parent` that the select gives it. The options take the related resource's query scope and [tenant](tenancy.md). For an edit form, add `query([("record", key)])`; a select that [ignores its record](../forms/relationship-select.md) leaves it out.

Dependent selects send `parent`, or `parent[]` repeated. A hidden or uneditable field answers `403`; a field with no source of options answers `404`. `filter_options::<R>(filter)` fetches a relationship filter's choices, which `assert_options()` reads too. Add `query([("values[]", key)])` to resolve the labels of the selected keys.

## Create and edit the related record in place

A select with [`create_option_form()` or `edit_option_form()`](../forms/relationship-select.md) answers these requests of its modal:

| Helper | Purpose |
|---|---|
| `option_form::<R>(field)` | Loads the create form |
| `create_option::<R, N>(field, input)` | Creates a related record from a `FormData<N>` |
| `edit_option_form::<R>(field, key)` | Loads the chosen record's edit form |
| `update_option::<R, N>(field, key, input)` | Saves the chosen record |

`assert_option_form()` reads a form's answer as the contract's `OptionForm`: its `heading`, the related resource's slug and URL (`resource`, `resource_url`) and its `form`, with the edited `record`, its `record_key`, the labels of its chosen options and the URLs of its files for an edit. A save takes the related resource's authorization, validation and hooks, then flashes the saved `option.value` and `option.label` to the page it came from. A save that sends JSON and fails validation answers `422`, which `assert_halogen_invalid(&["name"])` checks against the contract's errors.

Check `createOptionForm` and `editOptionForm` on the select's schema to see which buttons it offers. The requests need an editable select and the related resource's `view_any` and its `create` or `update` ability. A denial answers `403`; a record outside the scope answers `404`.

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

A [file upload](../forms/file-upload.md) first posts the file to `{panel}/uploads`, with the resource, the field and, on an edit form, the record. `upload::<R>(field, file)` sends it for a create form and `edit_upload::<R>(key, field, file)` for an edit form, and `assert_upload_token()` reads the token that the save then submits in the file's place. Carry the cookies of the upload's answer to the save: its token belongs to that session and expires after a day. `storage::fake(disk)` keeps the files in memory for `assert_exists`; edit pages give the files' preview URLs under `fileUrls`.

Use a dotted field path for an upload inside a [repeater](../forms/repeater.md) or a [builder](../forms/builder.md): `lines.photo` or `sections.banner.image`. Put the token in the item's field when you save. The validation errors name the item, such as `lines.1.photo`.

An upload without a login answers `401`. An unknown file field and a record outside the scope answer `404`; a denied create or update answers `403`. A file that breaks the field's rules answers `422` on `file`, which `assert_halogen_invalid(&["file"])` checks. Saving a token issued for another field, or a stored path that the record doesn't own, fails the field's validation.

## See also

- Reference: [Field basics](../forms/field-basics.md)
- Guide: [Make a field live](../forms/live-fields.md)
- Reference: [FileUpload](../forms/file-upload.md)
- Reference: [Testing reference](reference.md)
- Guide: [Test resource pages and writes](resources.md)
