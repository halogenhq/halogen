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

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/1]{meta='title="src/admin/resources/customers.rs" preview="A Tags input holding the tags wholesale and vip."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/1]{meta='title="admin/customers.go"'}

:rust[The column's type is `Json<Vec<String>>`, or an `Option` of it.]:go[The field's type is `db.JSON[[]string]`, or a pointer to it.] It saves the tags as a JSON list.

Pressing Enter adds a tag. If the user leaves the input with text still in it, that text becomes a tag as well. The input skips a tag that is already in the list.

If your team should only choose from a fixed list, use a [select](select.md). If each tag is a record of its own, use a [relationship select](relationship-select.md).

Like every field, a tags input has methods for its [label, help and required mark](fields.md).

## Saving the tags as text [#separated]

If you already keep the tags in a text column, you may join them with a separator. :rust[Pass it to `TagsInput::separated`:]:go[Pass it to `form.NewSeparatedTagsInput`:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/3]{meta='title="src/admin/resources/products.rs" preview="A Keywords input holding over-ear, noise cancelling, bluetooth and travel."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/3]{meta='title="admin/products.go"'}

The column then holds text such as `over-ear,bluetooth`. If it's nullable and there are no tags, Halogen saves `null`.

Typing the separator also adds a tag. This means a tag can't contain it. If yours might, save a JSON list instead. The separator can't be empty or only spaces, or the panel fails to start.

## Suggesting tags

You may offer the tags your team uses most with the :rust[`suggestions`]:go[`Suggestions`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/suggestions]{meta='title="src/admin/resources/customers.rs" preview="An open Tags input suggesting wholesale, vip and press."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/suggestions]{meta='title="admin/customers.go"'}

The input still accepts any other tag.

## Setting the default tags

You may start the create page with some tags using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/default]{meta='title="src/admin/resources/customers.rs" preview="A Tags input that starts with wholesale."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/default]{meta='title="admin/customers.go"'}

If the tags depend on who is creating the record, pass a function to :rust[`default_with`]:go[[`DefaultFunc`](fields.md#setting-a-default)].

## Adding a tag with other keys

Some people separate tags with a comma or a space. You may let those keys add a tag using :rust[`split_keys`]:go[`SplitKeys`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/4]{meta='title="admin/customers.go"'}

You may choose from a comma, a semicolon, a space and Tab. Enter always works. If you include a space, nobody can type a tag of two words.

## Changing how the tags look

You may show some text before each tag using :rust[`tag_prefix`]:go[`TagPrefix`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/5]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a hash before it."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/5]{meta='title="admin/customers.go"'}

To show text after each tag, use :rust[`tag_suffix`]:go[`TagSuffix`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/6]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each followed by the word customer."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/6]{meta='title="admin/customers.go"'}

This text is only for display. The saved tag is still `wholesale`.

By default, the tags are gray. You may give them another color using the :rust[`color`]:go[`Color`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/7]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip in light blue."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/7]{meta='title="admin/customers.go"'}

## Checking the tags

### Limiting the number of tags

You may set how many tags the field needs and how many it takes:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/limits]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/limits]{meta='title="admin/customers.go"'}

Once the field holds as many tags as :rust[`max_items`]:go[`MaxItems`] allows, the input adds no more. If the user removes every tag, :rust[`min_items(1)`]:go[`MinItems(1)`] refuses the empty list. To mark the field as required too, use :rust[`required`]:go[`Required`].

### Checking each tag

The :rust[`tag_rules`]:go[`TagRules`] method takes validation rules and checks every tag with them. These tags may only have letters, numbers, dashes and underscores, up to 20 characters:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/8]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/8]{meta='title="admin/customers.go"'}

### Accepting very long lists

As a safeguard, the server refuses more than 500 tags in one field. You may change this number using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/processing]{meta='title="admin/customers.go"'}

To remove the check, use :rust[`without_max_items_for_processing`]:go[`WithoutMaxItemsForProcessing`].

## Cleaning the tags

If people type characters you don't want to save, you may remove them using :rust[`strip_characters`]:go[`StripCharacters`]. Here `#vip` is saved as `vip`:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/11]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/11]{meta='title="admin/customers.go"'}

The input trims the spaces around each tag that the user types. By default, the server trims each tag too, unless your [panel's defaults](fields.md#setting-panel-defaults) turn this off. You may decide it for one field using :rust[`trim` or `without_trim`]:go[`Trim` or `WithoutTrim`], as on a [text input](text-input.md#cleaning-text-before-validation).

## Reordering tags

Tags are saved in the order they appear. You may let your team change that order using the :rust[`reorderable`]:go[`Reorderable`] method, which adds a handle to each tag:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/9]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle to drag it by."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/9]{meta='title="admin/customers.go"'}

The handles also work from the keyboard. Press Space to pick up a tag, move it with the arrow keys and press Space again.

If you also want buttons that move a tag back or forward, use :rust[`reorderable_with_buttons`]:go[`ReorderableWithButtons`]. You don't need to call both methods:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/10]{meta='title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle and two arrow buttons."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/10]{meta='title="admin/customers.go"'}

## Available methods

A tags input also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Tags | `TagsInput::new` | `NewTagsInput` | Edit a list of short values. |
| Text column | `TagsInput::separated` | `NewSeparatedTagsInput` | Join the tags with a separator. |
| Suggestions | `suggestions` | `Suggestions` | Offer tags without limiting the choices. |
| Keys | `split_keys` | `SplitKeys` | Add a tag with other keys besides Enter. |
| Text | `tag_prefix`, `tag_suffix` | `TagPrefix`, `TagSuffix` | Show text before or after each tag. |
| Color | `color` | `Color` | Color the tags. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Limit the number of tags. |
| Rules | `tag_rules` | `TagRules` | Check each tag. |
| Request limit | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the limit of 500. |
| Cleaning | `strip_characters`, `trim`, `without_trim` | `StripCharacters`, `Trim`, `WithoutTrim` | Remove characters or surrounding spaces. |
| Order | `reorderable`, `reorderable_with_buttons` | `Reorderable`, `ReorderableWithButtons` | Move the tags. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |
