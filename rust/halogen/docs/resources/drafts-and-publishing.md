# Drafts & Publishing

Keep a record as a draft and publish it with a button that sets its status.

## Introduction

Sometimes a record isn't ready for your customers yet. Your team starts a product today, adds its description tomorrow and puts it on sale next week. Until then, the product is a draft.

A draft is a normal record with a column that says so, such as a status. You may add a **Publish** button that saves the form and changes this status in one step. Pass it to the `save_buttons` method of the form:

```rs title="src/admin/resources/products.rs" preview="A draft product with a name, a description and the Draft status selected, above a Save button and a Publish button."
use halogen::form::{Form, SaveButton, TextInput, Textarea, ToggleButtons};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Textarea::new(Product::description)
                .required_if(Product::status, ProductStatus::Active),
            ToggleButtons::new(Product::status)
                .enum_options()
                .default(ProductStatus::Draft)
                .grouped(),
        ))
        .save_buttons([
            SaveButton::new("publish").set(Product::status, ProductStatus::Active)
        ])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextColumn::new(Product::status).badge(),
        ))
    }
}
```

**Save** keeps the product as a draft. **Publish** saves everything in the form too, and the status becomes "Active".

:::warning
Halogen doesn't hide a draft from your customers. Your website reads the same table, so its own queries must leave the drafts out.
:::

If you want to keep what someone types before they save it, see [drafts and autosave](../forms/drafts-and-autosave.md) instead. Those drafts stay in the browser.

## Starting with a draft

In the example above, the `default` method selects "Draft" on the Create page. Someone who only clicks **Create** gets a draft. If they click **Publish** there, the product is created and published at once.

The status is also a field of the form, so your team sees it and may change it back. If they shouldn't see it, use a [hidden field](../forms/hidden.md) for the status. The button can only set a field that is in the form.

## Adding a publish button

Create a button using `SaveButton::new` and give it a name. Then pass a field and its value to the `set` method. You may call it once for each field that the button changes:

```rs title="src/admin/resources/products.rs" preview="A draft product with Featured off, above Save, Publish and Publish on the home page buttons."
form.components((
    TextInput::new(Product::name).required().max_length(255),
    ToggleButtons::new(Product::status).enum_options().grouped(),
    Toggle::new(Product::featured),
))
.save_buttons([
    SaveButton::new("publish").set(Product::status, ProductStatus::Active),
    SaveButton::new("feature")
        .label("Publish on the home page")
        .set(Product::status, ProductStatus::Active)
        .set(Product::featured, true),
])
```

By default, the text on the button comes from its name. For example, `take-off-sale` becomes "Take off sale". You may write your own using `label`.

The buttons appear beside the form's own button, in the order you list them. They also work in a [modal](listing-records.md#simple-resources) and in the form of a [relation manager](managing-relationships.md). Pressing Enter or Cmd+S still saves the form without them.

A button does nothing after the save that **Save** wouldn't do. To send an email or call another service, use a [lifecycle hook](lifecycle-hooks.md) or an [action](../actions/index.md).

### Which fields a button may set

A button may set most fields, such as a select, a toggle, a text or a date. It can't set a password, a file, a list of items, a related record or a translated text. If you try, the panel doesn't start and the message names the button.

You write the value once, when the panel starts. For this reason, never pass the current time to `set`. To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written).

## Showing a button at the right time

If the form already holds the values of a button, the button is hidden. In the first example, **Publish** disappears once the product is active, so you don't need a condition for that.

You may show a button only while a [condition](../forms/conditional-fields.md) holds using `visible_when`, or hide it using `hidden_when`. To leave it out of the Create or the Edit page, use `hidden_on`. In this example, only a draft can be published, and only a product that isn't a draft can be taken off sale:

```rs title="src/admin/resources/products.rs" preview="An active product above a Save button and a Take off sale button."
form.components((
    TextInput::new(Product::name).required().max_length(255),
    ToggleButtons::new(Product::status).enum_options().grouped(),
))
.save_buttons([
    SaveButton::new("publish")
        .set(Product::status, ProductStatus::Active)
        .visible_when(field(Product::status).eq("draft")),
    SaveButton::new("take-off-sale")
        .set(Product::status, ProductStatus::Archived)
        .hidden_when(field(Product::status).eq("draft"))
        .hidden_on(Operation::Create),
])
```

A condition reads the form as it stands, before the button sets its values. The server checks it again when someone clicks the button.

## Asking for more before publishing

A draft may miss things that a published product needs. In the first example, the description has the `required_if` rule, so only an active product needs one.

The server sets the values of the button first and then checks the form. If the description is empty, **Publish** shows an error on it and saves nothing. **Save** still keeps the draft without a description. You may use any other [rule that depends on a field](../forms/validation.md#validation-rules) in the same way.

## Deciding who may publish

Often everyone may write a draft, but only some people may publish it. Add an ability to the policy:

```rs title="src/models/product.rs"
/// Only an admin puts a product on sale.
pub fn publish(user: &User) -> bool {
    user.is_admin()
}
```

Then pass it to the `editable_for` method of the status:

```rs title="src/admin/resources/products.rs"
form.components((
    TextInput::new(Product::name).required().max_length(255),
    ToggleButtons::new(Product::status)
        .enum_options()
        .grouped()
        .editable_for(ProductPolicy::publish),
))
.save_buttons([
    SaveButton::new("publish").set(Product::status, ProductStatus::Active)
])
```

The others still see the status, but they can't change it. They don't get the **Publish** button either, because a button never sets a field that the user can't change. If they send the request by hand, the server refuses it.

### Hiding only the button

You may also pass an ability to the `visible_for` method of the button:

```rs title="src/admin/resources/products.rs"
form.components((
    TextInput::new(Product::name).required().max_length(255),
    ToggleButtons::new(Product::status).enum_options().grouped(),
))
.save_buttons([SaveButton::new("publish")
    .set(Product::status, ProductStatus::Active)
    .visible_for(ProductPolicy::publish)])
```

:::warning
This only takes away the button. Anyone who may change the status can still select "Active" and click **Save**. To decide who may publish, protect the field.
:::

## Finding the drafts

Your team needs to find what isn't published yet. You may give the drafts a [tab](../tables/tabs-and-saved-views.md) with a count, or add a [filter](../tables/filters.md) on the status.

To publish several drafts at once, write a [bulk action](../actions/bulk-actions.md). A save button only works in a form.

## Publishing with autosave

If the edit page [saves itself](../forms/drafts-and-autosave.md#saving-automatically), it saves the status like any other field. An automatic save never clicks a button for your team, so a draft stays a draft until someone publishes it.

After the product is published, each pause in typing changes the live product. If that's a problem, leave autosave off for this resource.

## Testing a publish button

The browser sends the name of the button in the address of the save, as `?_button=publish`. Your test may do the same. This one checks that a product needs its description before it's published:

```rs title="tests/products.rs"
use app::models::{Product, ProductStatus, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use resources_data::drafts_and_publishing::publish::ProductResource;

/// The shop's panel with the page's catalog. A test of the app's own panel leaves out
/// `app = ..`, and `#[laravel::test]` serves its app.
fn with_drafts() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_drafts)]
async fn a_draft_needs_a_description_to_be_published(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let draft = create!(Product::factory() { status: ProductStatus::Draft }).await?;
    let publish = async |description: &str| {
        app.halogen()
            .query([("_button", "publish")])
            .update::<ProductResource>(
                &draft.slug,
                FormData::new()
                    .set(Product::name, &draft.name)
                    .set(Product::description, Some(description.to_owned()))
                    .set(Product::status, ProductStatus::Draft),
            )
            .acting_as(&admin)
            .await
    };

    publish("")
        .await
        .assert_unprocessable()
        .assert_invalid(&["description"]);
    publish("Closed-back, 40 hours a charge.")
        .await
        .assert_redirect_contains("/edit");

    let product = Product::find_or_fail(draft.id).await?;
    assert_eq!(product.status, ProductStatus::Active);
    Ok(())
}
```

A button that the user may not use answers with a 403 error, and one that the form doesn't have with a 404.

## Available methods

| Option | Method | Does |
|---|---|---|
| Buttons | `save_buttons` on a form | Add buttons beside the form's own. |
| Button | `SaveButton::new` | Create a button with a name. |
| Value | `set` | Set a field when the button saves the form. |
| Text | `label` | Write the text of the button. |
| Condition | `visible_when`, `hidden_when` | Show or hide the button while a condition holds. |
| Page | `hidden_on` | Leave the button out of a page. |
| Access | `visible_for` | Show the button to those with an ability. |
