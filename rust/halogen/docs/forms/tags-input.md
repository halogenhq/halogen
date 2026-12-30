# Tags Input

Let your team type a list of short words, such as labels or keywords.

## Introduction

A tags input lets your team type several short values into one field. Each value becomes a tag:

```rs title="src/admin/resources/customers.rs" preview="A Tags input holding the tags wholesale and vip."
use halogen::form::{Form, TagsInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TagsInput::new(Customer::tags)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

The tags are saved as a JSON list. The column's type is `Json<Vec<String>>`, or an `Option` of it.

Your team presses Enter to add a tag. If they leave the input with some text still in it, that text becomes a tag as well. The input skips a tag that is already in the list.

If each tag is a record that your team chooses by its title, use a [relationship select](relationship-select.md). The [Tags plugin](https://halogenhq.dev/plugins/tags) uses this input for the tags of Spatie's laravel-tags.

Like every field, a tags input has methods for its [label, help and required mark](fields.md).

## Saving the tags as text

If you keep the tags in a text column, you may join them with a separator. Pass it to `TagsInput::separated`:

```rs title="src/admin/resources/products.rs" preview="A Keywords input holding over-ear, noise cancelling, bluetooth and travel."
TagsInput::separated(Product::keywords, ",")
    .helper_text("Words shoppers search for, such as \"earbuds\"."),
```

The column then holds text such as `over-ear,bluetooth`. If there are no tags, Halogen saves `null` when the column is nullable.

Typing the separator also adds a tag, so a tag can't contain it. If yours might, save a JSON list instead. The separator can't be empty or only spaces, or the panel doesn't start.

## Suggesting tags

You may offer the tags that your team uses most with the `suggestions` method:

```rs title="src/admin/resources/customers.rs" preview="An open Tags input suggesting wholesale, vip and press."
TagsInput::new(Customer::tags).suggestions(["wholesale", "vip", "press"]),
```

Your team may still type any other tag. If someone types a suggested tag with other capitals, such as `VIP`, the input adds it as you wrote it.

## Taking only suggested tags

If your team shouldn't add other tags, call the `without_new_tags` method:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags)
    .suggestions(["wholesale", "vip", "press"])
    .without_new_tags(),
```

While someone types a tag that you don't suggest, the list says that nothing matches, and Enter adds nothing. The server checks each tag again when the form is saved. A record keeps the tags that it already has, even if you don't suggest them.

The input needs `suggestions` or [a search of your own](#store-related-values), or the panel doesn't start.

### Letting some users add a tag

Sometimes only a few people should add a tag. You may name the ability that decides using `new_tags_for`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags)
    .suggestions(["wholesale", "vip", "press"])
    .new_tags_for(TagPolicy::create),
```

Pass a method of a policy that takes only the user. In this example, an admin may add any tag, and everyone else chooses from the three.

### Changing the message

You may replace the message that shows when nothing matches using `empty_message`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags)
    .suggestions(["wholesale", "vip", "press"])
    .without_new_tags()
    .empty_message("No such tag. Ask an admin to add it."),
```

Someone who may add a tag never sees this message.

## Setting the default tags

You may start the create page with some tags using the `default` method:

```rs title="src/admin/resources/customers.rs" preview="A Tags input that starts with wholesale."
TagsInput::new(Customer::tags).default(["wholesale"]),
```

If the tags depend on who is creating the record, pass a function to `default_with`.

## Adding a tag with other keys

Some people separate tags with a comma or a space. You may let those keys add a tag using `split_keys`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space]),
```

You may choose from a comma, a semicolon, a space and Tab. Enter always works. If you include a space, nobody can type a tag of two words.

## Changing how the tags look

You may show some text before each tag using `tag_prefix`:

```rs title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a hash before it."
TagsInput::new(Customer::tags).tag_prefix("#"),
```

To show text after each tag, use `tag_suffix`:

```rs title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each followed by the word customer."
TagsInput::new(Customer::tags).tag_suffix(" customer"),
```

This text is only for display. The saved tag is still `wholesale`.

By default, the tags are gray. You may choose another color using the `color` method:

```rs title="src/admin/resources/customers.rs" preview="The tags wholesale and vip in light blue."
TagsInput::new(Customer::tags).color(Color::Info),
```

## Checking the tags

### Limiting the number of tags

You may set the lowest and highest number of tags using `min_items` and `max_items`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags).min_items(1).max_items(5),
```

Once the field holds the highest number, the input adds no more. If someone removes every tag, `min_items(1)` refuses the empty list. To mark the field as required too, use `required`.

### Checking each tag

You may check every tag with the same validation rules using the `tag_rules` method. These tags may only have letters, numbers, dashes and underscores, up to 20 characters:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags)
    .tag_rules([Rule::alpha_dash(), Rule::max_length(20)]),
```

### Accepting very long lists

By default, the server refuses more than 500 tags in one field. You may change this number using `max_items_for_processing`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags).max_items_for_processing(1_000),
```

## Cleaning the tags

If people type characters that you don't want to save, you may remove them using `strip_characters`. Here `#vip` is saved as `vip`:

```rs title="src/admin/resources/customers.rs"
TagsInput::new(Customer::tags).strip_characters(["#"]),
```

The input always trims the spaces around a tag that someone types. By default, the server trims each tag too, unless your [panel's defaults](fields.md#setting-panel-defaults) turn this off. You may decide it for one field using `trim` or `without_trim`, as on a [text input](text-input.md#cleaning-text-before-validation).

## Reordering tags

Tags are saved in the order they appear. You may let your team change that order using the `reorderable` method, which adds a handle and two arrow buttons to each tag:

```rs title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle and two arrow buttons."
TagsInput::new(Customer::tags).reorderable(),
```

The handles also work from the keyboard. Press Space to pick up a tag, move it with the arrow keys and press Space again.

You may leave out the arrow buttons using `without_reordering_buttons`. Some people can't drag, so only do this if the order hardly matters:

```rs title="src/admin/resources/customers.rs" preview="The tags wholesale and vip, each with a handle to drag it by."
TagsInput::new(Customer::tags)
    .reorderable()
    .without_reordering_buttons(),
```

## Loading and saving the tags yourself

Sometimes no column holds the tags. For example, they may be rows of a table that several models share. You may then write a [related value](../customization/custom-components.md#storing-a-value-in-another-table), which loads the tags of each record, searches them and saves them.

Implement `RelatedValue` for your type, with a `Vec<String>` as its value. Set `SEARCHES` to `true` to suggest tags from its `search` method. Then pass a name and your type to `TagsInput::related`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{
    Change, Form, Read, RelatedOption, RelatedValue, Save, TagsInput,
};
use laravel::str::Str;

use crate::models::{Product, Tag};

/// A product's tags by name, which its `product_tag` rows hold.
pub struct TagNames;

impl RelatedValue<Product> for TagNames {
    type Value = Vec<String>;

    const SEARCHES: bool = true;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        let mut names = Vec::with_capacity(products.len());
        for product in products {
            let tags = product.tags().query().get().await?;
            names.push(tags.into_iter().map(|tag| tag.name).collect());
        }
        Ok(names)
    }

    async fn search(
        &self,
        search: &str,
        _read: &Read,
    ) -> laravel::Result<Vec<RelatedOption>> {
        let tags = Tag::query()
            .filter(Tag::name.contains(search))
            .order_by(Tag::name.asc())
            .limit(20)
            .get()
            .await?;
        Ok(options(tags))
    }

    async fn labels(
        &self,
        names: &[String],
        _read: &Read,
    ) -> laravel::Result<Vec<RelatedOption>> {
        let tags = Tag::query()
            .filter(Tag::name.is_in(names.to_vec()))
            .get()
            .await?;
        Ok(options(tags))
    }

    async fn save(
        &self,
        product: &Product,
        names: Vec<String>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let mut keys = Vec::with_capacity(names.len());
        for name in names {
            let slug = name.slug();
            let named = Tag::name.eq(&name) | Tag::slug.eq(&slug);
            let tag = match Tag::query().filter(named).first().await? {
                Some(tag) => tag,
                None => Tag::create().slug(slug).name(name).await?,
            };
            keys.push(tag.id);
        }
        product.tags().sync(keys).await?;
        Ok(None)
    }
}

fn options(tags: Vec<Tag>) -> Vec<RelatedOption> {
    tags.into_iter()
        .map(|tag| RelatedOption::new(tag.name.clone(), tag.name))
        .collect()
}

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TagsInput::related("tag_names", TagNames)])
}
```

The value of each option is the tag. The input doesn't show the option's label.

`save` receives every tag in the input, in order. Here it creates the tags that don't exist. Halogen saves them in the same transaction as the record, so a failure undoes both.

If you also call `without_new_tags` or `new_tags_for`, the server passes each tag that the record doesn't have to `labels`. It refuses the ones that aren't in the answer.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow, you may wait longer using the `search_debounce` method:

```rs title="src/admin/resources/products.rs"
TagsInput::related("tag_names", TagNames)
    .search_debounce(Duration::from_millis(500)),
```

## Available methods

A tags input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Tags | `TagsInput::new` | Edit a list of short values. |
| Text column | `TagsInput::separated` | Join the tags with a separator. |
| Custom storage | `TagsInput::related` | Load, search and save the tags in your own code. |
| Suggestions | `suggestions` | Offer tags without limiting the choices. |
| Other tags | `without_new_tags`, `new_tags_for` | Take only suggested tags, from everyone or from those without an ability. |
| Empty message | `empty_message` | Change the text that shows when nothing matches. |
| Search delay | `search_debounce` | Wait longer before a search. |
| Keys | `split_keys` | Add a tag with other keys besides Enter. |
| Text | `tag_prefix`, `tag_suffix` | Show text before or after each tag. |
| Color | `color` | Color the tags. |
| Count | `min_items`, `max_items` | Limit the number of tags. |
| Rules | `tag_rules` | Check each tag. |
| Request limit | `max_items_for_processing` | Change the limit of 500. |
| Cleaning | `strip_characters`, `trim`, `without_trim` | Remove characters or surrounding spaces. |
| Order | `reorderable`, `without_reordering_buttons` | Move the tags, or by their handles alone. |
| Initial value | `default`, `default_with` | Prefill the create page. |
