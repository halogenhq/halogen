# Icon Picker

Let your team search for an icon and save its name.

## Introduction

An icon picker lets your team choose an icon by looking at it. For example, each category of the shop may have an icon in the store's menu:

```rs title="src/admin/resources/categories.rs" preview="An open Icon picker with a search box above a grid of icons, where the headphones are chosen."
use halogen::form::{Form, IconPicker};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([IconPicker::new(Category::icon)
            .helper_text("The shelf's icon in the store's menu.")])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
}
```

The picker offers every [Lucide](https://lucide.dev/icons/) icon. If you've added [icon sets](../panels/appearance.md#icon-sets) to the panel, theirs come first. Your team may search by the words of an icon's name, such as "shopping bag".

The name of the icon is saved in a text column, such as `headphones`. The name of an icon from a set starts with `custom:`, as in `custom:shop-icons-mark`. When the form is submitted, the server refuses a name that doesn't belong to an icon.

If the column is nullable and the field isn't required, the input also has a button to clear the icon.

Like every field, an icon picker has methods for its [label, help and required mark](fields.md).

## Showing the chosen icon

To draw the icon in a list, pass the same field to an [icon column](../tables/icon-column.md#showing-a-stored-icon). It finds the icon from the saved name:

```rs title="src/admin/resources/categories.rs" preview="Headphones, a speaker and a watch, each beside the name of its category."
IconColumn::new(Category::icon),
TextColumn::new(Category::name),
```

On the View page, an [icon entry](../infolists/icon-entry.md#showing-a-stored-icon) does the same.

## Limiting the icons

If your store only uses a few icons, pass them to the `only` method:

```rs title="src/admin/resources/categories.rs" preview="An open Icon picker offering headphones, a speaker, a watch and a camera."
IconPicker::new(Category::icon).only([
    Icon::Headphones,
    Icon::Speaker,
    Icon::Watch,
    Icon::Camera,
]),
```

The picker shows them in this order, and the server refuses any other icon.

You may also list an icon that your own [frontend code registers](../panels/appearance.md#icon-sets). The server doesn't know these icons, so the picker only offers them when you name them here.

## Setting a default value

You may start the create page with an icon using the `default` method:

```rs title="src/admin/resources/categories.rs" preview="An Icon input holding a package on the create page."
IconPicker::new(Category::icon).default(Icon::Package),
```

If you limit the icons, the default must be one of them, or the panel doesn't start.

If the icon depends on who opens the form, pass a function to `default_with`. A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

An icon picker also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Icon | `IconPicker::new` | Pick an icon and save its name. |
| Choices | `only` | Offer these icons in this order and reject any other. |
| Initial value | `default`, `default_with` | Prefill the create page. |
