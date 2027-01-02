---
title: Relationship Select
description: Let your team choose related records, create one without leaving the form or pick one from a tree.
---

## Introduction

A relationship select lets your team choose a record of another model, such as the customer of an order. :rust[Pass the foreign key and the column to show as the label to `Select::relationship`:]:go[Create a select on the foreign key, then pass the relationship and the column to show as the label to the `Relationship` method:]:php[Go through the relationship to the column to show as the label, and pass it to `Select::relationship`:]

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/1]{meta='title="src/admin/resources/orders.rs" preview="An open Customer select offering Ethan Carter, who is chosen, Hugo Fontaine and Poppy Turner."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/resource.go#forms/relationship-select/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/RelationshipSelect/OrderResource.php#forms/relationship-select/1]{meta='title="app/Admin/OrderResource.php"'}

:::php
The relationship's method needs its return type, as in `customer(): BelongsTo`. Halogen reads it to tell a relationship from a column, and the models of an older application may not have it.
:::

Your team sees the customers' names, and the key of the chosen one is saved in `customer_id`.

The options load when someone opens the list. As they type, Halogen searches the records on the server. The list loads 50 records at a time, and more as someone scrolls to its end.

By default, a search reads every related record. If there are many and your database is PostgreSQL, let the table of the related resource search the same column by [trigrams](../tables/searching.md#trigram), and create the trigram index of that column. The select then reads the same index.

For options that aren't records, use a plain [select](select.md). Both have the same methods for the [placeholder and messages](select.md#customizing-the-empty-state), the [search delay](select.md#changing-the-search-delay) and the [icons and text beside the field](select.md#adding-text-or-an-icon-beside-the-field).

### Which records appear

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start.

The select offers the records that this resource lets the user list. It follows the resource's query and its :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] [policy](../users/policies.md). When the form is saved, the server checks that the chosen record is one of them. A record that was already chosen may stay, even if the user can't list it.

## Setting a default record

You may choose a record in advance on the create page by passing its key to the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/default]{meta='title="src/admin/resources/products.rs" preview="A Category select on a create page, with Audio chosen in advance."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/default]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/default]{meta='title="app/Admin/ProductResource.php"'}

If the default depends on who is creating the record, pass a function that returns the key to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`], as you would for any [select](select.md#setting-a-default-option).

## Many-to-many relationships

To choose several records through a join table, use :rust[`Select::belongs_to_many`]:go[`form.NewBelongsToManySelect` with a function that returns the field to show]:php[`Select::belongsToMany`]. In this example, a product has many tags:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/4]{meta='title="src/admin/resources/products.rs" preview="A Tags select holding Wireless, Noise cancelling, Bestseller and Travel, open on the list of six tags."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/4]{meta='title="app/Admin/ProductResource.php"'}

When the form is saved, Halogen adds and removes rows in the join table to match the choice. It does this in the same transaction as the record, so a failure undoes both.

For a short list of records, you may show them all as a [checkbox list](checkbox-list.md#choosing-related-records) instead. To let your team fill in columns of each join row, use a [repeater](repeater.md#editing-a-join-table).

### Limiting the number of records

You may set how many records your team must choose using :rust[`min_items`]:go[`MinItems`]:php[`minItems`], and how many they may choose using :rust[`max_items`]:go[`MaxItems`]:php[`maxItems`]:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/max-items]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/max-items]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/max-items]{meta='title="app/Admin/ProductResource.php"'}

If nothing is chosen, the form sends an empty list, and the server refuses it when there is a minimum. The minimum is only skipped when a request leaves the field out or sends `null`.

By default, a request may hold 500 keys. You may [change this limit](select.md#limiting-the-size-of-a-request) as you would for any select.

### Saving values to the join table

Your join table may have columns of its own. If the form should always write the same values to them, use the :rust[`pivot_data`]:go[`PivotData`]:php[`pivotData`] method. Here, every tag that the form saves is marked as curated:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/relationship-select/pivot-data]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/relationship-select/pivot-data]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/pivot-data]{meta='title="app/Admin/ProductResource.php"'}

Halogen writes these values to the rows it adds and to the rows it keeps.

## Limiting the records [#limit-the-choices]

You may offer only some of the records using the :rust[`scope`]:go[`Scope`]:php[`queryUsing`] method. Your function receives the query.:rust[ If the choice depends on the user, use `query_with`, whose function also receives the user. If you use both, both apply.]:go[ If the choice depends on the user, use `QueryFunc`, whose function receives the context, the query and the user. If you use both, both apply.] In this example, staff who take phone orders can only choose customers in Canada:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/6]{meta='title="app/Admin/OrderResource.php"'}

The same query applies when the form is saved, so the server refuses any other record.

By default, the records are in the order of the label's column. If your query orders them, the list follows that order.

### Leaving out the record being edited

Some models relate to themselves, such as a category with a parent category. A record shouldn't be its own parent, so you may leave it out using the :rust[`ignore_record`]:go[`IgnoreRecord`]:php[`ignoreRecord`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/11]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/11]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/11]{meta='title="app/Admin/CategoryResource.php"'}

This example shows the categories as a [tree](#tree-selects). In a tree, the method also leaves out every record below the one being edited.

## Searching other columns

By default, the search looks in the column that you show as the label. You may search other columns using the :rust[`searchable_columns`]:go[`SearchableColumns`]:php[`searchableColumns`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/7]{meta='title="app/Admin/OrderResource.php"'}

These columns replace the label's, so add that one to the list if your team should still search by it.:rust[ To search columns of different types, call the method once for each type.]

## Customizing the options

### Changing the label

If one column can't tell two records apart, you may build the label yourself using the :rust[`option_label_with`]:go[`OptionLabelFunc`]:php[`optionLabelUsing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/8]{meta='title="src/admin/resources/orders.rs" preview="An open Customer select with each customer’s email in brackets after the name."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/8]{meta='title="app/Admin/OrderResource.php"'}

This only changes the label. The search and the order still use the column that you chose.

### Adding descriptions

You may show a line of text under each label using the :rust[`option_description_with`]:go[`OptionDescriptionFunc`]:php[`optionDescriptionUsing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/9]{meta='title="src/admin/resources/orders.rs" preview="An open Customer select with each customer’s email under the name."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/9]{meta='title="app/Admin/OrderResource.php"'}

:rust[Return `None`]:go[Return an empty string]:php[Return `null`] for a record that has nothing to show.

### Adding images

You may show an image before each label using the :rust[`option_image_with`]:go[`OptionImageFunc`]:php[`optionImageUsing`] method. Your function returns the URL of the image:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/10]{meta='title="src/admin/resources/products.rs" preview="An open Category select with a small round picture before each category."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/10]{meta='title="app/Admin/ProductResource.php"'}

:rust[Return `None`]:go[Return an empty string]:php[Return `null`] for a record without an image.

## Loading the options

By default, the options load when someone opens the list. You may load them with the page instead using the :rust[`preload`]:go[`Preload`]:php[`preload`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/preload]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/preload]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/preload]{meta='title="app/Admin/OrderResource.php"'}

The list then opens without a wait, but the page makes one more request each time someone opens it.

The list holds 50 records at a time. You may change this number using the :rust[`options_limit`]:go[`OptionsLimit`]:php[`optionsLimit`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/options-limit]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/options-limit]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/options-limit]{meta='title="app/Admin/OrderResource.php"'}

## Creating a record from the select

Your team may need a record that doesn't exist yet. You may let them create it without leaving the form using the :rust[`create_option_form`]:go[`CreateOptionForm`]:php[`createOptionForm`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/12]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/12]{meta='title="app/Admin/ProductResource.php"'}

When someone types a name in the list, the last option offers to create a record with it. A window opens with the form of the related resource, and the name is filled in already. Once the record is saved, the select chooses it.

The record is created as it would be on the related resource's own page, with the same policy, validation and [hooks](../resources/lifecycle-hooks.md). The option only appears for users who may list the related records and create one.

### Using a shorter form

The full form may be more than your team needs at that moment. You may ask for fewer fields using the :rust[`create_option_form_with`]:go[`CreateOptionFormWith`]:php[`createOptionFormUsing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/13]{meta='title="app/Admin/OrderResource.php"'}

Each field must also be in the related resource's own form, or the panel doesn't start.

Include every field that a new record needs. :rust[Halogen doesn't check this when the panel starts, so your team only sees the error when they save the form.]:go[If one is missing, the panel doesn't start.]:php[If one is missing, the panel doesn't start.]

### Editing the chosen record

You may also let your team correct the chosen record using the :rust[`edit_option_form`]:go[`EditOptionForm`]:php[`editOptionForm`] method. It adds a pencil button inside the field:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/14]{meta='title="src/admin/resources/orders.rs" preview="An order’s Edit page with a pencil button inside the Customer select, where Ethan Carter is chosen."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/14]{meta='title="app/Admin/OrderResource.php"'}

The button opens the form of the related resource. Saving it works as it does on that resource's own edit page, with the same validation and hooks. The label in the select then changes to match.

The button appears for users who may list the related records. To open the form and save it, they must also be allowed to update the chosen record.

A select of several records can't have this button. :rust[The code doesn't compile.]:go[If it does, the panel doesn't start.]:php[If it does, the panel doesn't start.]

### Where a select may open a form

A select may create and edit its options in:

- the form of a resource or a [relation manager](../resources/managing-relationships.md)
- an item of a [repeater](repeater.md) or a [builder](builder.md), and the fields of a [related record](sections.md#edit-one-related-record)
- the modal of a resource's or a relation manager's [action](../actions/modals.md#collecting-input)

The select that opened the window chooses the record, so a new speaker lands in the item that asked for one. In a modal, the user must be allowed to run the action too.

The panel doesn't start if you use these methods in a filter, a page or a dashboard, or in the options of an export or an import.

## Choosing a record from a table

A name isn't always enough to find the right record. You may let your team choose from the table of the related resource using the :rust[`table_select`]:go[`TableSelect`]:php[`tableSelect`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/15]{meta='title="src/admin/resources/orders.rs" preview="An order’s Edit page with a table button inside the Customer select, where Ethan Carter is chosen."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/15]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/15]{meta='title="app/Admin/OrderResource.php"'}

:rust[Pass the related resource as the type. ]The button opens the table in a window, with its columns, search, sorting, filters and tabs. The table only lists the records that the select offers, and it leaves out the resource's actions. The button only appears for users who may list those records.

Your team may still search in the select itself. The table works in the form of a resource or a [relation manager](../resources/managing-relationships.md). An item and a modal can't open one.

## Tree selects [#tree-selects]

If your records form a tree, such as categories within categories, you may show them that way. :rust[Pass the foreign key, the label's column and the column that holds the parent's key to `Select::tree`:]:go[Pass the foreign key, the relationship, the related record's label and the key of its parent to `form.NewTreeSelect`:]:php[Pass the label's column and the column that holds the parent's key to `TreeSelect::relationship`:]

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/mod.rs#forms/relationship-select/5]{meta='title="src/admin/resources/products.rs" preview="An open Category tree with Headphones chosen under Audio, and Kitchen closed."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/5]{meta='title="app/Admin/ProductResource.php"'}

By default, the tree opens the branches that lead to the chosen record. You may open every branch using the :rust[`expanded`]:go[`Expanded`]:php[`expanded`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/tree_selects.rs#forms/relationship-select/tree-selects-3]{meta='title="src/admin/resources/products.rs" preview="An open Category tree with the branches of Audio and Kitchen open."'}

::include[../../go/examples/shop/docs/forms/relationship-select/tree-selects/admin/categories.go#forms/relationship-select/tree-selects-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/tree-selects-3]{meta='title="app/Admin/ProductResource.php"'}

A tree loads its records at once and has no search. By default, it takes the first 1,000, in the order of their labels. You may change this number using the :rust[`options_limit`]:go[`OptionsLimit`]:php[`optionsLimit`] method. For a long list, use a relationship select.

You may limit the records of a tree using :rust[`scope`]:go[`Scope`]:php[`queryUsing`]. If your query leaves out a record, the records below it don't appear either.

## Choosing between several models [#morph-to-select]

A polymorphic relationship may point to records of more than one model. For example, a banner on the store's home page may open a product or a category:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-banner-model]{meta='title="src/models/banner.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/models/banner.go#forms/relationship-select/morph-to-select-banner-model]{meta='title="models/banner.go"'}

::include[../../php/examples/shop/docs/app/Models/Banner.php#forms/relationship-select/morph-to-select-banner-model]{meta='title="app/Models/Banner.php"'}

:::go
List both models in the `Morphs` option of your application, so Laravel can find them by name.
:::

:::php
Give both models a short name with `Relation::morphMap` in a service provider, as in `['product' => Product::class]`. Without one, Laravel stores the full name of the class.
:::

You may edit both columns of the relationship with one field. Your team chooses the type first, then a record of that type. :rust[Pass the two columns to `MorphToSelect::new` with a `MorphToSelectType` for each model:]:go[Pass the relationship to `form.NewMorphToSelect` with a `form.NewMorphToSelectType` for each model:]:php[Pass the relationship to `MorphToSelect::make` with a `MorphType` for each model:]

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-banner-form]{meta='title="src/admin/resources/banners.rs" preview="An Opens field with Product chosen as the type and Aria Wireless Headphones as the record."'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-banner-form]{meta='title="admin/banners.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/morph-to-select-banner-form]{meta='title="app/Admin/BannerResource.php"'}

Each type takes :rust[the column]:go[a function that returns the field]:php[the column] to show as the label of its records. When someone changes the type, the chosen record is cleared.

Each model needs a resource in the panel, and the field follows the [same rules](#which-records-appear) as any relationship select. You may add each model once.:rust[ A field takes up to 32 types.]

:::rust
If either column can't be null, the field is required without calling `required`. If both can be null, your team may leave both empty, but not only one.
:::

:::go
If either column can't be null, the field is required without calling `Required`. If both can be null, your team may leave both empty, but not only one.
:::

:::php
By default, your team must choose a record. If both columns can be null, call `nullable`. Your team may then leave both empty, but not only one.
:::

You may explain the choice below the two inputs using :rust[`helper_text`]:go[`HelperText`]:php[`helperText`], and add a short note beside the label using :rust[`hint`]:go[`Hint`]:php[`hint`]:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-notes]{meta='title="src/admin/resources/banners.rs" preview="An Opens field with Home page beside its label and a line about the banner below its two inputs."'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-notes]{meta='title="admin/banners.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/morph-to-select-notes]{meta='title="app/Admin/BannerResource.php"'}

The field also has the methods from the [fields page](fields.md) that set its label and placeholder, require it, disable it, hide it or place it in the grid.

### Customizing each type

By default, the label of a type comes from the model's morph name, so `blog_post` becomes "Blog post". You may change it using the :rust[`label`]:go[`Label`]:php[`label`] method of the type. Each type also has its own query, search columns and options:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-active-products]{meta='title="src/admin/resources/banners.rs" preview="A field with Catalog product chosen, open on three products with a product code under each name."'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-active-products]{meta='title="admin/banners.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/morph-to-select-active-products]{meta='title="app/Admin/BannerResource.php"'}

A type has the same methods as a relationship select for [labels, descriptions and images](#customizing-the-options) and for the [number of records](#loading-the-options) to load.

You may also let your team create, edit or choose the records of a type in a window:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-type-modals]{meta='title="src/admin/resources/banners.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-type-modals]{meta='title="admin/banners.go"'}

::include[../../php/examples/shop/docs/forms/relationship-select.php#forms/relationship-select/morph-to-select-type-modals]{meta='title="app/Admin/BannerResource.php"'}

:::rust
Here, `table_select` doesn't take a resource, since the type already names the model.
:::

### Using the field in a repeater

You may use the field in a [repeater](repeater.md) too. Its types can't open forms or tables there, so leave out those methods. :rust[Put both columns on the item:]:go[Put both columns on the item:]:php[The items must be related records whose model has the relationship:]

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-carousel-model]{meta='title="src/models/carousel.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/models/carousel.go#forms/relationship-select/morph-to-select-carousel-model]{meta='title="models/carousel.go"'}

::include[../../php/examples/shop/docs/app/Models/Slide.php#forms/relationship-select/morph-to-select-carousel-model]{meta='title="app/Models/Slide.php"'}

::include[../../php/examples/shop/docs/app/Models/Carousel.php#forms/relationship-select/morph-to-select-carousel-model]{meta='title="app/Models/Carousel.php"'}

Then add the field to the form of the item:

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-carousel-form]{meta='title="src/admin/resources/carousels.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-carousel-form]{meta='title="admin/carousels.go"'}

::include[../../php/examples/shop/docs/app/Repeaters/Guides/CarouselResource.php#forms/relationship-select/morph-to-select-carousel-form]{meta='title="app/Admin/CarouselResource.php"'}

:::php
The items of a JSON column can't hold this field, since they have no relationship.
:::

## Available methods

A relationship select also has the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| One record | `Select::relationship` | `NewSelect`, `Relationship` | `Select::relationship` | Save the key of the chosen record. |
| Several records | `Select::belongs_to_many` | `NewBelongsToManySelect` | `Select::belongsToMany` | Save the selection through a join table. |
| Starting record | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Choose a record in advance on the create page. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | `minItems`, `maxItems` | Bound the number of selected records. |
| Join values | `pivot_data` | `PivotData` | `pivotData` | Write fixed values to the join rows. |
| Records | `scope`, `query_with` | `Scope`, `QueryFunc` | `queryUsing` | Limit the records that can be found and saved. |
| Own record | `ignore_record` | `IgnoreRecord` | `ignoreRecord` | Leave out the record being edited. |
| Search | `searchable_columns` | `SearchableColumns` | `searchableColumns` | Search other columns than the label's. |
| Details | `option_label_with`, `option_description_with`, `option_image_with` | `OptionLabelFunc`, `OptionDescriptionFunc`, `OptionImageFunc` | `optionLabelUsing`, `optionDescriptionUsing`, `optionImageUsing` | Build a label, a description or an image from each record. |
| Loading | `preload`, `options_limit` | `Preload`, `OptionsLimit` | `preload`, `optionsLimit` | Load the options with the page or change how many load at a time. |
| Create | `create_option_form`, `create_option_form_with` | `CreateOptionForm`, `CreateOptionFormWith` | `createOptionForm`, `createOptionFormUsing` | Create a record in a window, with its full form or a shorter one. |
| Edit | `edit_option_form` | `EditOptionForm` | `editOptionForm` | Edit the chosen record in a window. |
| Table | `table_select` | `TableSelect` | `tableSelect` | Choose from the related resource's table. |
| Tree | `Select::tree`, `expanded` | `NewTreeSelect`, `Expanded` | `TreeSelect::relationship`, `expanded` | Show the records as a tree and open its branches. |
| Several models | `MorphToSelect::new`, `MorphToSelectType::new` | `NewMorphToSelect`, `NewMorphToSelectType` | `MorphToSelect::make`, `MorphType::make` | Choose a type, then one of its records. |
