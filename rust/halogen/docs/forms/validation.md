# Validation

Check what your team enters, from simple text rules to checks against the database.

## Introduction

You add validation rules to the fields themselves. They apply when your team creates a record and when they edit one:

```rs title="src/admin/resources/products.rs" preview="A Price of -5.00 with an error below it saying it must be at least 0."
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required().max_length(255),
        TextInput::new(Product::sku)
            .label("SKU")
            .required()
            .max_length(32),
        TextInput::new(Product::price)
            .prefix("$")
            .required()
            .min_value(0.0),
    ))
}
```

If a value breaks a rule, nothing is saved and the error appears under the field. The server checks every rule. The browser checks many of them too, so your team often sees a mistake before sending the form.

To require a value always, on one page or under a condition, see [requiring a value](fields.md#requiring-a-value). Some fields have rules of their own, such as the limits of a [number](text-input.md#setting-a-minimum-and-maximum) or a [date](date-time-picker.md#limiting-the-dates), the number of [choices](select.md#limiting-the-number-of-options) and the [size of a file](file-upload.md#limiting-what-your-team-may-upload).

## Requiring a value depending on another field

You may require a field while another one holds a certain value using `required_if`. In this example, a shipped order needs its shipping date:

```rs title="src/admin/resources/orders.rs" preview="A Shipped status and an empty Shipped at picker with a required asterisk."
use halogen::form::*;

use crate::models::Order;
use crate::models::OrderStatus;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .required_if(Order::status, OrderStatus::Shipped),
    ))
}
```

The asterisk appears as soon as someone selects "Shipped".

To require the field for every value except one, use `required_unless`. Here every product except a draft needs its cost:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, Select, TextInput};

use crate::models::{Product, ProductStatus};

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        TextInput::new(Product::cost)
            .prefix("$")
            .required_unless(Product::status, ProductStatus::Draft),
    ))
}
```

You may call these methods more than once. The field is then required as soon as one of them asks for it. For a condition on several fields, use `required_when`, as shown under [conditional fields](conditional-fields.md#requiring-or-disabling-a-field).

### Requiring a value beside another

Sometimes it only matters whether another field is filled in. The `required_with` method requires a value when the other field has one. For example, a sale price needs the date the sale ends:

```rs title="src/admin/resources/products.rs" preview="A Sale price of 199.00 and an empty Sale ends at picker with a required asterisk."
use halogen::form::{DateTimePicker, Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sale_price).prefix("$"),
        DateTimePicker::new(Product::sale_ends_at).required_with(Product::sale_price),
    ))
}
```

The `required_without` method requires a value when the other field is empty. Here a product without a description needs keywords instead:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput, Textarea};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Textarea::new(Product::description),
        TextInput::new(Product::keywords).required_without(Product::description),
    ))
}
```

### Requiring a value beside a switch

If the other field is a [toggle](toggle.md) or a [checkbox](checkbox.md), use `required_if_accepted`. It requires a value while the other field is on:

```rs title="src/admin/resources/orders.rs" preview="Gift wrap is on, above an empty Gift message with a required asterisk."
use halogen::form::{Form, Textarea, Toggle};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Toggle::new(Order::gift_wrap),
        Textarea::new(Order::notes)
            .label("Gift message")
            .required_if_accepted(Order::gift_wrap),
    ))
}
```

To require the switch itself to be on, use `accepted`. To require it to be off, use `declined`. The [toggle](toggle.md#requiring-the-switch-to-be-on) page shows both.

## Requiring an empty field

You may refuse a value that makes no sense yet using `prohibited_if`. For example, a pending order can't have a shipping date:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, Select};

use crate::models::{Order, OrderStatus};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .prohibited_if(Order::status, OrderStatus::Pending),
    ))
}
```

To allow a value in one case only, use `prohibited_unless`. Here only an active product may have a sale price:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, Select, TextInput};

use crate::models::{Product, ProductStatus};

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        TextInput::new(Product::sale_price)
            .prefix("$")
            .prohibited_unless(Product::status, ProductStatus::Active),
    ))
}
```

To refuse every value, use `prohibited`. These rules show an error and leave the field on the page. If your team shouldn't see the field at all, [hide it](conditional-fields.md#showing-or-hiding-a-field) instead.

### Filling one field or the other

Sometimes your team may fill in either of two fields, but not both. The `prohibits` method requires the other field to be empty while this one has a value. In this example, a category has a color or an image, but not both:

```rs title="src/admin/resources/categories.rs"
use halogen::form::{ColorPicker, FileUpload, Form};

use crate::models::Category;

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components((
        ColorPicker::new(Category::color).prohibits(Category::image),
        FileUpload::new(Category::image).image(),
    ))
}
```

## Comparing with another field

You may require two fields to differ using `different`. Here the keywords of a product can't be a copy of its name:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name),
        TextInput::new(Product::keywords).different(Product::name),
    ))
}
```

The `same` method requires both values to match. To ask someone to type an email address twice, use `confirmed`. It compares the field with the one that has the same name and `_confirmation` after it, as shown under [extra inputs](fields.md#extra-inputs).

You may also compare two [numbers](text-input.md#comparing-two-numbers) or two [dates](date-time-picker.md#comparing-with-another-picker).

To ask for a [different value in each item](repeater.md#requiring-different-values) of a repeater, use `distinct`. It ignores empty values. The panel doesn't start if you use it outside a repeater or a [builder](builder.md).

## Checking text

These rules belong to the [text input](text-input.md), the [textarea](textarea.md) and the [Markdown editor](markdown-editor.md).

### Limiting the length

You may set the shortest and longest text using `min_length` and `max_length`. For an exact number of characters, use `length`:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        TextInput::new(Customer::name).min_length(2).max_length(255),
        TextInput::new(Customer::country).length(2),
    ))
}
```

### Limiting the characters

The `alpha_dash` method accepts letters, numbers, dashes and underscores. Here it keeps spaces and symbols out of a product code:

```rs title="src/admin/resources/products.rs" preview="An SKU input holding AUD-1001, which takes letters, numbers, dashes and underscores."
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku).label("SKU").alpha_dash()])
}
```

There are stricter methods too:

- `alpha_num` accepts letters and numbers.
- `alpha` accepts letters alone.
- `ascii` refuses accents and other scripts, for a system that can't read them.

### Matching a pattern

If your codes have a fixed shape, you may describe it with a regular expression using `regex`. This one accepts `AUD-1001`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .label("SKU")
        .regex(r"^[A-Z]{3}-\d{4}$")])
}
```

Start the pattern with `^` and end it with `$`. Without them, the server accepts text that only contains a match, while the browser always checks the whole text. Inside brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.

To refuse a pattern, use `not_regex`. Only the server checks it.

If you [fill a slug from a name](text-input.md#filling-one-field-from-another), the slug may hold letters of any script, such as `tai-nghe-không-dây`. This pattern accepts them:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Derive, Form, TextInput};

use crate::models::Product;

const SLUG: &str =
    r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        TextInput::new(Product::slug)
            .derive_from(Product::name, Derive::Slug)
            .required()
            .regex(SLUG)
            .unique(),
    ))
}
```

### Checking the start and the end

You may require a beginning using `starts_with`, and refuse an ending using `doesnt_end_with`. Each one takes a list, and one match is enough:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .label("SKU")
        .starts_with(["AUD-", "OUT-"])
        .doesnt_end_with(["-TEST"])])
}
```

The `ends_with` and `doesnt_start_with` methods work the same way.

### Allowing or refusing words

You may refuse certain words using `not_one_of`. In this example, the store already has pages at these addresses:

```rs title="src/admin/resources/categories.rs"
use halogen::form::{Form, TextInput};

use crate::models::Category;

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components([TextInput::new(Category::slug)
        .required()
        .not_one_of(["cart", "checkout", "search", "admin"])])
}
```

The `one_of` method accepts the listed words alone. If your team should pick one of them, a [select](select.md) is easier to use.

### Checking a format

Some formats have a method of their own, which takes no argument:

- `uuid` and `ulid` check an identifier.
- `ip` checks an IP address, and `ipv4` and `ipv6` check one version of it.
- `mac_address` checks the address of a network device.
- `json` checks that the text is valid JSON.
- `hex_color` checks a color such as `#1d4ed8`.

For an email address, a phone number or a URL, see the [text input](text-input.md#asking-for-an-email-address-phone-number-or-url).

## Keeping a value unique

You may refuse a value that another record already has using `unique`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .label("SKU")
        .required()
        .unique()])
}
```

When your team edits a product, it may keep its own code.

:::warning
Also add a unique index to the column. Two people may save the same value at the same moment, and only the database can refuse the second one. The form then shows the error under the field, as if the first save had come earlier.
:::

An index may also cover something that no field checks, such as two columns together. If it refuses a save, or the restore of a deleted record, nothing changes and the user reads that another record already has these values. In a panel with [tenants](../users/tenancy.md#checking-unique-values), the message only says that these values can't be saved, because the other record may belong to another tenant.

You may compare with some of the records only, using `unique_where`. Here a category can't take the name of a top-level one:

```rs title="src/admin/resources/categories.rs" preview="A category named Audio with an error saying a top-level category has this name."
use halogen::form::{Form, RuleKind, TextInput};

use crate::models::Category;

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components([TextInput::new(Category::name)
        .required()
        .max_length(255)
        .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
        .validation_message(
            RuleKind::Unique,
            "A top-level category has this :attribute.",
        )])
}
```

### Values of deleted records

If your resource keeps a [trash](../resources/deleting-records.md), the records in it still count. A product in the trash keeps its SKU, so your team can restore it at any time. The error for a second product says that the SKU is taken. It doesn't mention the trash, since not everyone may see it.

To let your team use the SKU of a deleted product again, leave the trash out using `unique_where`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .label("SKU")
        .required()
        .unique_where(|rule| rule.filter(Product::deleted_at.is_null()))])
}
```

A unique index on the column counts the trash too, so it has to leave out the same records. On PostgreSQL and SQLite, replace it with a partial index:

```sql
create unique index products_sku_unique on products (sku) where deleted_at is null
```

MySQL and MariaDB have no partial indexes, so let deleted records keep their values there. Once another product has taken the SKU of a deleted one, the database refuses to restore the deleted one.

### Checking another table

You may look for the value in another model using `unique_in`. In this example, a customer can't use the email address of a team member:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};

use crate::models::{Customer, User};

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([TextInput::new(Customer::email)
        .email()
        .unique_in(User::email)])
}
```

This also helps on a [page of your own](../panels/custom-pages.md), whose form belongs to no model. In a panel with [tenants](../users/tenancy.md), the rule only looks at the current tenant's records if the model's resource belongs to a tenant.

You may limit the check to some records of that model using `unique_in_where`. Here a category can't take the address of an active product:

```rs title="src/admin/resources/categories.rs"
use halogen::form::{Form, TextInput};

use crate::models::{Category, Product, ProductStatus};

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components([TextInput::new(Category::slug)
        .unique_in_where(Product::slug, |rule| {
            rule.filter(Product::status.eq(ProductStatus::Active))
        })])
}
```

## Checking that a record exists

A [relationship select](relationship-select.md) already checks that the chosen record exists. If your team types a number instead, you may check it using `exists_in`:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};

use crate::models::{Customer, Order};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([TextInput::new(Order::customer_id)
        .label("Customer number")
        .integer()
        .exists_in(Customer::id)])
}
```

To accept only some of the records, use `exists_in_where`. This form only takes customers in the United States:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};

use crate::models::{Customer, Order};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([TextInput::new(Order::customer_id)
        .label("Customer number")
        .integer()
        .exists_in_where(Customer::id, |rule| {
            rule.filter(Customer::country.eq("United States"))
        })])
}
```

## Using your own rules

You may add any Laravel rule to a field using `rule`. In this example, the text must be in capitals:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use laravel::validation::Rule;

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku).rule(Rule::uppercase())])
}
```

Only the server checks a rule that you add this way. If a method above does the same, use the method, since the browser may check it too.

### Depending on the user or the record

Some rules depend on who is saving. You may return them from the resource's `rules` hook, which receives the user and the record. In this example, only an admin may cancel an order:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, Rule, Rules, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20),
            Select::new(Order::status).enum_options().required(),
        ))
    }

    /// Only an admin cancels an order.
    fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
        if user.is_admin() {
            return Rules::new();
        }
        Rules::new()
            .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Start with `Rules::new()`, then call `field` with each column you want to check and a list of its rules. When someone creates a record, the record is `None`. The `Rule::one_of` and `Rule::not_one_of` rules take values of the column's type. To use another Laravel rule, pass it to `Rule::from`.

These rules are added to those of the field. The form must have a field for the column, or the panel doesn't start.

## Changing the error message

You may replace the message of a rule using `validation_message`. By default, a message calls the field by its label. You may choose another name for it using `validation_attribute`:

```rs title="src/admin/resources/orders.rs" preview="A Shipped order with no date and the error A shipped order needs its ship date."
use halogen::form::*;

use crate::models::Order;
use crate::models::OrderStatus;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .required_if(Order::status, OrderStatus::Shipped)
            .validation_attribute("ship date")
            .validation_message(
                RuleKind::Required,
                "A shipped order needs its :attribute.",
            ),
    ))
}
```

Halogen writes the field's name in place of `:attribute`. A message for `RuleKind::Required` covers every way of requiring the field, such as `required_on` and `required_if`.

Other rules have placeholders of their own. For example, `:max` stands for the limit, so the message stays right when you change the limit:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, RuleKind, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .max_length(32)
        .validation_attribute("stock code")
        .validation_message(
            RuleKind::MaxLength,
            "Keep the :attribute within :max characters.",
        )])
}
```

A kind is named after its rule's method: `RuleKind::StartsWith` for `starts_with`, `RuleKind::Uuid` for `uuid`. These kinds cover more than one method:

| Kind | In code |
|---|---|
| Required | `RuleKind::Required` |
| `unique` and its variants | `RuleKind::Unique` |
| `exists_in` and its variants | `RuleKind::Exists` |
| A pattern or a phone number | `RuleKind::Regex` |
| Listed words and the options of a select | `RuleKind::OneOf` |

A rule added with `rule` has no kind. To change its message, call `message` on the Laravel rule itself.

## Checking a field as your team leaves it

By default, the server checks the form when it's submitted. The `live_validation` method checks one field as soon as someone changes it and moves on. This is useful for a value that may already be taken:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::sku)
        .label("SKU")
        .required()
        .unique()
        .live_validation()])
}
```

The check uses Laravel's Precognition, which runs the rules and saves nothing. You may [turn it on for the whole panel](fields.md#setting-panel-defaults), then turn it off for one field using `without_live_validation`.

## Available methods

These methods work on any field, except the one for lists:

| Option | Method | Does |
|---|---|---|
| Required by value | `required_if`, `required_unless` | Require a value when another field holds a value, or unless it does. |
| Required by presence | `required_with`, `required_without` | Require a value when another field is filled or blank. |
| Required by a switch | `required_if_accepted` | Require a value while a switch is on. |
| Empty | `prohibited`, `prohibited_if`, `prohibited_unless` | Refuse a value always, on a match or unless there is one. |
| One of two | `prohibits` | Require the other field to be empty. |
| Comparison | `same`, `different` | Match another field or differ from it. |
| Unique | `unique`, `unique_where` | Refuse a value another record has. |
| Unique elsewhere | `unique_in`, `unique_in_where` | Refuse a value found in another model. |
| Existing | `exists_in`, `exists_in_where` | Require a value found in another model. |
| List | `distinct` | Require a different value in each item. Only for a field inside a repeater or a builder. |
| Laravel rules | `rule` | Add a rule of Laravel or your own. |
| Name | `validation_attribute` | Change what messages call the field. |
| Message | `validation_message` | Replace the message of a kind of rule. |
| Timing | `live_validation`, `without_live_validation` | Check the field as someone leaves it, or on submission. |

These methods belong to the fields that hold text:

| Option | Method | Does |
|---|---|---|
| Length | `min_length`, `max_length`, `length` | Set the shortest, longest or exact length. |
| Characters | `alpha`, `alpha_num`, `alpha_dash`, `ascii` | Limit the characters. |
| Pattern | `regex`, `not_regex` | Require or refuse a pattern. |
| Start | `starts_with`, `doesnt_start_with` | Require or refuse a prefix. |
| End | `ends_with`, `doesnt_end_with` | Require or refuse an ending. |
| Words | `one_of`, `not_one_of` | Accept or refuse listed words. |
| Identifiers | `uuid`, `ulid` | Check an identifier. |
| Network | `ip`, `ipv4`, `ipv6`, `mac_address` | Check an address. |
| Other formats | `json`, `hex_color` | Check JSON or a color. |

These belong to a switch, a text input or the resource:

| Option | Method | Does |
|---|---|---|
| Agreement | `accepted`, `declined` | Require a switch to be on or off. |
| Confirmation | `confirmed` | Match the field ending in `_confirmation`. |
| Resource rules | `rules`, `Rules::new`, `field` | Add rules for the user or the record. |
