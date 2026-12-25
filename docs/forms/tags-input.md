---
title: Tags Input
description: Let your team type a list of short words, such as labels or keywords.
type: reference
related:
  - forms/select
  - forms/relationship-select
  - forms/key-value
  - forms/validation
filament: TagsInput
api:
  rust: halogen::form::TagsInput
  go: halogenhq.dev/halogen/form.TagsInput
---

## Introduction

A tags input lets your team type several short values into one field. Each value becomes a tag:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/1]{meta='title="src/admin/resources/customers.rs" preview="A Tags input holding the tags wholesale and vip."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/1]{meta='title="app/Admin/CustomerResource.php"'}

The tags are saved as a JSON list. :rust[The column's type is `Json<Vec<String>>`, or an `Option` of it.]:go[The field's type is `db.JSON[[]string]`, or a pointer to it.]:php[In your model, cast the column to `array`.]

Your team presses Enter to add a tag. If they leave the input with some text still in it, that text becomes a tag as well. The input skips a tag that is already in the list.

If your team should only choose from a fixed list, use a [select](select.md). If each tag is a record of its own, use a [relationship select](relationship-select.md). :rust[The [Tags plugin](https://halogenhq.dev/plugins/tags) has a field for the tags of Spatie's laravel-tags.]:go[The [Tags plugin](https://halogenhq.dev/plugins/tags) has a field for the tags of Spatie's laravel-tags.]

Like every field, a tags input has methods for its [label, help and required mark](fields.md).

## Saving the tags as text [#separated]

If you keep the tags in a text column, you may join them with a separator. Pass it to :rust[`TagsInput::separated`]:go[`form.NewSeparatedTagsInput`]:php[`TagsInput::separated`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/3]{meta='title="src/admin/resources/products.rs" preview="A Keywords input holding over-ear, noise cancelling, bluetooth and travel."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/3]{meta='title="app/Admin/ProductResource.php"'}

The column then holds text such as `over-ear,bluetooth`. If there are no tags, Halogen saves `null` :rust[when the column is nullable]:go[when the column is nullable]:php[when you call the `nullable` method].

Typing the separator also adds a tag, so a tag can't contain it. If yours might, save a JSON list instead. The separator can't be empty or only spaces, or the panel doesn't start.

## Suggesting tags

You may offer the tags that your team uses most with the :rust[`suggestions`]:go[`Suggestions`]:php[`suggestions`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/suggestions]{meta='title="src/admin/resources/customers.rs" preview="An open Tags input suggesting wholesale, vip and press."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/suggestions]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/suggestions]{meta='title="app/Admin/CustomerResource.php"'}

Your team may still type any other tag.

## Setting the default tags

You may start the create page with some tags using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/default]{meta='title="src/admin/resources/customers.rs" preview="A Tags input that starts with wholesale."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/default]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/default]{meta='title="app/Admin/CustomerResource.php"'}

If the tags depend on who is creating the record, pass a function to :rust[`default_with`]:go[[`DefaultFunc`](fields.md#setting-a-default)]:php[[`defaultUsing`](fields.md#setting-a-default)].

## Adding a tag with other keys

Some people separate tags with a comma or a space. You may let those keys add a tag using :rust[`split_keys`]:go[`SplitKeys`]:php[`splitKeys`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/4]{meta='title="app/Admin/CustomerResource.php"'}

You may choose from a comma, a semicolon, a space and Tab. Enter always works. If you include a space, nobody can type a tag of two words.

## Changing how the tags look

You may show some text before each tag using :rust[`tag_prefix`]:go[`TagPrefix`]:php[`tagPrefix`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/5]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a hash before it."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/5]{meta='title="app/Admin/CustomerResource.php"'}

To show text after each tag, use :rust[`tag_suffix`]:go[`TagSuffix`]:php[`tagSuffix`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/6]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each followed by the word customer."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/6]{meta='title="app/Admin/CustomerResource.php"'}

This text is only for display. The saved tag is still `wholesale`.

By default, the tags are gray. You may choose another color using the :rust[`color`]:go[`Color`]:php[`color`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/7]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip in light blue."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/7]{meta='title="app/Admin/CustomerResource.php"'}

## Checking the tags

### Limiting the number of tags

You may set the lowest and highest number of tags using :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`]:php[`minItems` and `maxItems`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/limits]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/limits]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/limits]{meta='title="app/Admin/CustomerResource.php"'}

Once the field holds the highest number, the input adds no more. If someone removes every tag, :rust[`min_items(1)`]:go[`MinItems(1)`]:php[`minItems(1)`] refuses the empty list. To mark the field as required too, use :rust[`required`]:go[`Required`]:php[`required`].

### Checking each tag

You may check every tag with the same validation rules using the :rust[`tag_rules`]:go[`TagRules`]:php[`tagRules`] method. These tags may only have letters, numbers, dashes and underscores, up to 20 characters:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/8]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/8]{meta='title="app/Admin/CustomerResource.php"'}

### Accepting very long lists

By default, the server refuses more than 500 tags in one field. You may change this number using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:php[`maxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/processing]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/processing]{meta='title="app/Admin/CustomerResource.php"'}

## Cleaning the tags

If people type characters that you don't want to save, you may remove them using :rust[`strip_characters`]:go[`StripCharacters`]:php[`stripCharacters`]. Here `#vip` is saved as `vip`:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/11]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/11]{meta='title="app/Admin/CustomerResource.php"'}

The input always trims the spaces around a tag that someone types. By default, the server trims each tag too, unless your [panel's defaults](fields.md#setting-panel-defaults) turn this off. You may decide it for one field using :rust[`trim` or `without_trim`]:go[`Trim` or `WithoutTrim`]:php[`trim` or `withoutTrim`], as on a [text input](text-input.md#cleaning-text-before-validation).

## Reordering tags

Tags are saved in the order they appear. You may let your team change that order using the :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`] method, which adds a handle to each tag:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/9]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle to drag it by."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/9]{meta='title="app/Admin/CustomerResource.php"'}

The handles also work from the keyboard. Press Space to pick up a tag, move it with the arrow keys and press Space again.

To add buttons that move a tag back or forward as well, use :rust[`reorderable_with_buttons`]:go[`ReorderableWithButtons`]:php[`reorderableWithButtons`]. You don't need to call both methods:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/mod.rs#forms/tags-input/10]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle and two arrow buttons."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/10]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/tags-input.php#forms/tags-input/10]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

A tags input also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tags | `TagsInput::new` | `NewTagsInput` | `TagsInput::make` | Edit a list of short values. |
| Text column | `TagsInput::separated` | `NewSeparatedTagsInput` | `TagsInput::separated` | Join the tags with a separator. |
| Suggestions | `suggestions` | `Suggestions` | `suggestions` | Offer tags without limiting the choices. |
| Keys | `split_keys` | `SplitKeys` | `splitKeys` | Add a tag with other keys besides Enter. |
| Text | `tag_prefix`, `tag_suffix` | `TagPrefix`, `TagSuffix` | `tagPrefix`, `tagSuffix` | Show text before or after each tag. |
| Color | `color` | `Color` | `color` | Color the tags. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | `minItems`, `maxItems` | Limit the number of tags. |
| Rules | `tag_rules` | `TagRules` | `tagRules` | Check each tag. |
| Request limit | `max_items_for_processing` | `MaxItemsForProcessing` | `maxItemsForProcessing` | Change the limit of 500. |
| Cleaning | `strip_characters`, `trim`, `without_trim` | `StripCharacters`, `Trim`, `WithoutTrim` | `stripCharacters`, `trim`, `withoutTrim` | Remove characters or surrounding spaces. |
| Order | `reorderable`, `reorderable_with_buttons` | `Reorderable`, `ReorderableWithButtons` | `reorderable`, `reorderableWithButtons` | Move the tags. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |
