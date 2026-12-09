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

Test what a resource's form shows each user and what its live parts answer, with requests that send what the browser sends.

Before you start: [Test resource pages and writes](resources.md), which opens the pages and saves the records.

## Assert on the fields

The field assertions read the form as the browser draws it when the page opens. `assert_form_field_exists` and `assert_form_field_does_not_exist` check that the form holds a field, inside a layout or not. `form_field(name)` returns what the page tells the browser about it, such as whether it is required and how long it may be:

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

What a field's props hold is its builder's options, under the names the schema gives them, as `maxLength` for `max_length`. The [schema reference](../reference/schema.md) lists every prop.

## Check hidden, disabled and read-only fields

The state assertions run the field's conditions as the browser does when the page opens:

| Assertion | Passes when |
|---|---|
| `assert_form_field_hidden(name)`, `assert_form_field_visible(name)` | The field starts hidden, or shown |
| `assert_form_field_disabled(name)`, `assert_form_field_enabled(name)` | The field starts disabled, or enabled |
| `assert_form_field_read_only(name)` | The field is read-only: through `read_only`, through `editable_by` for a user the policy doesn't let change it, or because the record's form is locked |
| `assert_form_field_does_not_exist(name)` | The field isn't on the page, as a field that `visible_to` keeps from the user |

`hidden_on` and `visible_on` decide by the page's operation: create, edit or View. The list counts as create, since the create page's form comes with it, and as edit when a simple resource's list opens its edit modal. `visible_when`, `hidden_when` and `disabled_when` run against the form's starting values: the record's on the edit and View pages and in an edit modal, the defaults on the create page. A hidden, disabled or read-only field submits nothing, so its value reads as `null` to the conditions of the other fields.

A field that [`visible_to`](../forms/field-authorization.md) withholds isn't on the user's pages at all, which is what `assert_form_field_does_not_exist` checks, and `assert_form_field_hidden` fails on it, since it isn't there to hide. Test such a field as each role that sees it differently, in one test per role.

## Change a live field

`form_state::<R>(input)` changes one [live field](../forms/live-fields.md) of the resource's form the way the browser does when the user edits it. `input`, a `FormData` of the model, holds the form's state before the change, and `set(column, value)` changes that column's field, which runs its `after_state_updated`. Without `record(key)`, the state is the create page's; with it, the edit page's for that record. The change passes the same authorization as the page's save, and writes nothing.

Configure an `after_state_updated` hook before testing it. For example, a hook on `Product::name` can set `Product::slug` through the form’s state. Send the name with `form_state::<ProductResource>(FormData::new()).set(Product::name, "Aria headphones")`, authenticate with `acting_as(&admin)`, and await the response. Then `assert_set(Product::slug, "aria-headphones")` checks the hook’s change. Shop’s `derive_from` slug runs in the browser; test that derivation in a [browser](browser-tests.md).

The awaited change is a `FormStateResponse`. `assert_set(column, value)` checks a value that the hook wrote, `assert_not_set(column)` that it kept the user's value, and `patch()` returns the whole change: the values it wrote and, for each field it touched, the options or whether the field is hidden, required or disabled. The response dereferences to the framework's `TestResponse`, so a refusal is checked as on any response:

- `403` when the user may not change the field, or the policy doesn't let them save the form;
- `404` for a field that the page doesn't show or that has no `after_state_updated`, and for a record that the resource's query scope leaves out.

A user's live changes share one rate limit with the form's live validation.

## Fetch a relationship select's options

A searchable relationship select fetches its options from the server as the user types. `options::<R>(field)` makes that request for the select on `field`, searching with the panel's `search`, and answers a JSON list of `value` and `label` pairs:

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

The options come through the related model's resource, with its query scope and, under a [tenant](tenancy.md), the request's tenant, so a user is offered only the records they may see. On an edit page, `query([("record", key)])` names the open record, which a select that [ignores the record](../forms/relationship-select.md) leaves out. A select whose options follow other fields sends their values, as `query([("parent", 3)])`, or one `parent[]` pair per parent in order. The answer is `403` for a field that `visible_to` withholds or that the user may not change, and `404` for a field that loads no options.

`filter_options::<R>(filter)` does the same for a relationship filter of the list, and with `query([("values[]", key)])` fetches the options of the keys given, as the list does to label the chips of its active filters.

## Create and edit the related record in place

A relationship select with [`create_option_form()` or `edit_option_form()`](../forms/relationship-select.md) opens the related resource's form in a modal. Four helpers send that modal's requests, each naming the page's resource `R` and the select's field:

- `option_form::<R>(field)` gets the create form, which the modal asks for as it opens;
- `create_option::<R, N>(field, input)` saves a related record from it, with `input` a `FormData` of the related model `N`;
- `edit_option_form::<R>(field, key)` loads the edit form of the chosen record;
- `update_option::<R, N>(field, key, input)` saves it.

Both forms arrive as JSON, with a `heading`, such as "Create customer", the related resource's slug in `resource`, and the `form`. The edit form also holds the `record`, its route key in `recordKey`, and the `optionLabels` of its own relationship choices. A save goes through the related resource's write path, with its policy, validation and hooks, then back to the sending page, whose `option` flash holds the saved record's `value` and `label` as the select shows them.

The page tells the browser which buttons the user gets: `form_field(name)["createOptionForm"]` and `["editOptionForm"]` are `true` when the related resource allows them, and absent when it doesn't. The requests are refused as the buttons are: `403` when the user may not change the select or the related resource's policy refuses the form (`view_any` and `create` for the create form, `view_any` and `update` for the edit form), and `404` for a key outside the related resource's query scope.

## Upload a file

A [file field](../forms/file-upload.md) uploads each file on its own, before the form is sent, to `POST {panel}/uploads`, and the form then submits the upload's token in the file's place. A test makes the same two requests: the upload, a multipart form that names the resource in `resource`, the field in `field`, and on an edit page the record's route key in `record`; and the save, carrying the upload's cookies, with the token where the file goes:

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

The token is good for a day, in the session that uploaded it, so the save sends the upload's cookies with `with_cookies_from(&uploaded)`. The framework's `storage::fake(disk)` keeps the stored files in memory, where `assert_exists` finds them, and the edit page then previews each stored file from its `fileUrls` prop, by the field's path and the file's path.

A field inside a [repeater](../forms/repeater.md)'s items or a [builder](../forms/builder.md)'s blocks is named by its path in the form: `lines.photo` for the photo in each line, and `sections.banner.image` for the image of the banner blocks, the block's type between the list and its field. Its save puts the token in the item's own field, and an error names the item, as `lines.1.photo`.

The upload is refused before anything is kept: `401` without a login, `404` for a field that isn't a file field of the page and for a `record` outside the resource's query scope, `403` for a user who may not create the resource's records or, with `record`, update that record, and `422` on `file` for a file that breaks the field's rules. A token that another field uploaded, or a path that the record doesn't hold, is a validation error on the field and fills nothing.

## See also

- Reference: [Field basics](../forms/field-basics.md)
- Guide: [Make a field live](../forms/live-fields.md)
- Reference: [FileUpload](../forms/file-upload.md)
- Guide: [Test resource pages and writes](resources.md)
