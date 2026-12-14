---
title: Hidden
description: Hidden supplies an invisible browser input or a server-assigned create value.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Hidden
---

`Hidden` can carry input through the browser or assign a column entirely on the server.

## Usage

A phone order should record the team member who took it. In `OrderResource::form`, `Hidden::fill_on_create` reads the signed-in user's ID and assigns `Order::user_id`.

::include[../../../rust/examples/shop/docs/forms-fields/src/hidden.rs#forms/hidden/1]{meta='title="src/admin/resources/orders.rs"'}

**Binds to:** a column that can decode the serialized value you supply.

**Compiles only on:** columns implementing `FormValue` for the constructor. Use server assignment when the user must have no say in the value.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Browser-carried values](#hiddennew) | `Hidden::new` | a column | Carry a value in the form. |
| [Server assignments](#hiddenfill_on_create) | `Hidden::fill_on_create` | a column, `Fn(&User) -> value` | Compute the assignment on Create. |
| [Initial value](#default) | `default` | A value compatible with the column | Supply a fixed starting value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Get the starting value from the user. |

[Field basics](field-basics.md) covers shared settings. Apply [validation rules](validation-rules.md) to browser input.

## Browser-carried values [#hiddennew]

In the product form, pair a PDF [upload](file-upload.md) with a hidden field for its original filename. `store_file_names_in` names the companion column.

::include[../../../rust/examples/shop/docs/forms-fields/src/hidden.rs#forms/hidden/2]{meta='title="src/admin/resources/products.rs"'}

`Hidden::new` draws no visible control. A request can still supply a different value, so validate it like any other input.

[`Hidden::new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.new)

## Server assignments [#hiddenfill_on_create]

`fill_on_create` keeps the assignment off every page and ignores submitted values for that column. Edit preserves it. The callback must take the panel's user type or Create returns a server error.

[`Hidden::fill_on_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.fill_on_create)

## Values

A default initializes a browser field on Create. Edit loads the saved value.

### Initial value [#default]

At a collection counter, start `Order::shipping_method` at `ShippingMethod::Pickup`. The default also fills a missing writable value on Create.

::include[../../../rust/examples/shop/docs/forms-fields/src/hidden.rs#forms/hidden/3]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default)

### Initial value from the user [#default_with]

`default_with` can choose a starting value for each user. Return a value the column accepts. The user can still submit a different value.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default_with)

## Testing

Register the order form with the server assignment. The [test](../testing/forms.md) sends an admin's ID while signed in as staff, then finds order `10500` and checks that it holds the staff ID.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/hidden.rs#forms/hidden/4]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
