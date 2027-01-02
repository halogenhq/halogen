# Custom Components

Draw your own field, column, entry, filter or layout, and let Halogen validate and save its value.

## Introduction

When none of Halogen's fields fits your data, you may write your own control and use it like any other field. For example, you may write a stepper for counting stock, or a map for picking an address.

A custom component has two halves:

- **On the server**, you name the component and describe the data that it receives.
- **In the browser**, you write the component that draws it with React, Vue or Svelte, whichever [your panel's renderer](../getting-started/installation.md#choosing-a-renderer) uses.

Halogen shows the label, the help text and the errors, validates the value and saves it with the form.

This page starts with a field. [Columns and entries](#drawing-a-column-or-an-entry), [filters](#drawing-a-filter) and [layouts](#drawing-a-layout) work in the same way. To use the panel's own buttons and menus in your component, see [Panel Controls](panel-controls.md). To write a component that works with every renderer, see [Custom Elements](custom-elements.md).

## Creating a field

You may create the files of a field using this command:

```shell
laravel make:halogen-component StockStepper
```

It also adds the component to your panel.

For a table column, add `--column`. For an infolist entry, add `--entry`. For a filter or a layout, you write the server half yourself.

The first component also gets a build of its own. The command writes `vite.halogen.config.ts`, adds the scripts that build your components to `package.json`, and prints an `npm install` line with the packages that you still need. Run that line, and not one of your own, since your application's Vite must keep its version.

In Vue, the build needs TypeScript 5 or 6 to read the types of your props. `@halogenhq/vue` brings it, unless your application has another version.

### Describing the field on the server

This stepper receives the number of units that one press adds:

```rs title="src/admin/components/stock_stepper.rs"
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` control receives besides its field's props.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    /// How many units one press of a button adds or takes away.
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
    type Value = i32;
}
```

- `COMPONENT` is the name that you register the component with.
- `Props` is the data that the component receives. Use `()` if it needs none.
- `Value` is the type of the value. The database column must have the same type, or an `Option` of it. You may use numbers, texts, booleans and dates. A type of your own must implement `FormValue`.

Users can read the props in their browser, so only send what they may see.

### Adding the field to a form

Add the component to a form like any other field. You may call the [methods that all fields have](../forms/fields.md) on it, such as `label` and `required`:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomField;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::components::{StockStepper, StockStepperProps};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            StockStepper::new(Product::stock, StockStepperProps { step: 10 })
                .label("Stock")
                .required()
                .live_on_blur(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

Your code doesn't compile if you use the field for a column of another type, such as the SKU:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::custom::CustomField;
use halogen::form::Form;

use crate::admin::components::{StockStepper, StockStepperProps};
use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([StockStepper::new(Product::sku, StockStepperProps { step: 10 })])
}
```

The compiler reports:

```text
error[E0277]: a component whose `Value` is `i32` can't bind to a column of type `String`
```

### Setting a default value

You may fill in the field on the create page using the `default` method:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomField;
use halogen::form::{Form, TextInput};

use crate::admin::components::{StockStepper, StockStepperProps};
use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        StockStepper::new(Product::stock, StockStepperProps { step: 10 }).default(20),
    ))
}
```

### Sending data that depends on the user

You may choose the data for each user in a closure, using the `props_with` method. `halogen::user` returns the user who opens the form. Here one press moves more units for an admin:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomField;
use halogen::form::{Form, TextInput};

use crate::admin::components::{StockStepper, StockStepperProps};
use crate::models::{Product, User};

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        StockStepper::new(Product::stock, StockStepperProps { step: 10 }).props_with(
            async || {
                let user = halogen::user::<User>().await?;
                let step = if user.is_admin() { 50 } else { 10 };
                Ok(StockStepperProps { step })
            },
        ),
    ))
}
```

Halogen uses the data of `new` where there is no user, such as in the panel's startup check.

The data only changes what the browser shows. If the user must not do something, check it again on the server.

## Drawing the field

The command also creates a JSON Schema that describes the props and the value. Keep it the same as the server half:

```json {title="resources/js/halogen/stock-stepper.schema.json"}
{
  "title": "StockStepperProps",
  "type": "object",
  "properties": { "step": { "type": "integer" } },
  "required": ["step"],
  "additionalProperties": false,
  "$defs": { "StockStepperValue": { "type": "integer" } }
}
```

You may generate TypeScript types from the schema:

```shell
npm run types:halogen
```

Run it again after you change a schema. It writes a `.schema.d.ts` file beside each one.

Your component shows `field.value`, and calls `field.onChange` when the user changes it:

```tsx title="resources/js/halogen/components/stock-stepper.tsx" tab="React" tab-group="renderer"
import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/react';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

export default function StockStepper(field: CustomFieldProps<StockStepperProps, StockStepperValue>) {
    return (
        <Input
            type="number"
            id={field.controlId}
            step={field.props.step}
            value={String(field.value ?? '')}
            disabled={field.disabled}
            aria-describedby={field.describedBy}
            aria-invalid={Boolean(field.error)}
            onBlur={field.onBlur}
            onChange={({ currentTarget: { valueAsNumber } }) =>
                field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)
            }
        />
    );
}
```

```svelte title="resources/js/halogen/components/stock-stepper.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Input } from '@halogenhq/svelte';
    import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

    let field: CustomFieldProps<StockStepperProps, StockStepperValue> = $props();
</script>

<Input
    id={field.controlId}
    type="number"
    step={field.props.step}
    value={String(field.value ?? '')}
    disabled={field.disabled}
    aria-describedby={field.describedBy}
    aria-invalid={Boolean(field.error)}
    onblur={() => field.onBlur?.()}
    oninput={({ currentTarget: { valueAsNumber } }) =>
        field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)
    }
/>
```

```vue title="resources/js/halogen/components/stock-stepper.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/vue';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

const field = defineProps<CustomFieldProps<StockStepperProps, StockStepperValue>>();

function change(event: Event) {
    const { valueAsNumber } = event.currentTarget as HTMLInputElement;
    field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber);
}
</script>

<template>
    <Input
        :id="field.controlId"
        type="number"
        :step="field.props.step"
        :value="String(field.value ?? '')"
        :disabled="field.disabled"
        :aria-describedby="field.describedBy"
        :aria-invalid="Boolean(field.error)"
        @blur="field.onBlur?.()"
        @input="change"
    />
</template>
```

`Input` is the panel's own input, so your field has the size, focus and error style of the fields around it. [Panel Controls](panel-controls.md) lists the other controls that you may use.

A field receives these props, with the same names in every framework:

| Prop | Use |
|---|---|
| `props` | The data from the server. |
| `component` | The field's own settings, such as its `name` and `label`. |
| `value` | The current value, or `null` when the field is empty. |
| `onChange` | Call it with the next value, or with `null` when the user clears the field. |
| `onBlur` | Call it when the user leaves the control. Halogen then sends a value that it held back, and checks the field if it uses [live validation](../forms/validation.md). |
| `controlId` | Use it as the `id` of the control, so that a click on the label focuses it. |
| `describedBy`, `error` | Use `describedBy` as the `aria-describedby` of the control, and mark the control as invalid when there is an `error`. A screen reader then reads the help text and the error. |
| `disabled` | Don't let the user change the value while it is `true`. |
| `options` | [Search for options](#searching-for-options), when the field offers them. |
| `upload` | [Upload a file](#uploading-files), when the field accepts files. |

In Vue, `onChange` and `onBlur` are also functions that you call, and not events that you emit.

### Reading and changing other fields

`useFormContext` returns the form around your component. This field for a sale price shows the discount from the `price` field. Its button also clears the date on which the sale ends:

```tsx title="resources/js/halogen/components/sale-price.tsx" tab="React" tab-group="renderer"
import type { CustomFieldProps } from '@halogenhq/core';
import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/react';

export default function SalePrice(field: CustomFieldProps<null, string>) {
    const form = useFormContext()!;
    const price = useFormSelector(form, ({ values }) => Number(values.price));
    const discount = price > 0 && field.value ? Math.round((1 - Number(field.value) / price) * 100) : 0;

    function endSale() {
        field.onChange(null);
        form.set('sale_ends_at', null);
    }

    return (
        <div className="flex items-center gap-2">
            <Input
                id={field.controlId}
                inputMode="decimal"
                value={field.value ?? ''}
                disabled={field.disabled}
                aria-describedby={field.describedBy}
                aria-invalid={Boolean(field.error)}
                onBlur={field.onBlur}
                onChange={(event) => field.onChange(event.currentTarget.value || null)}
            />
            <span>{discount}%</span>
            <Button type="button" variant="outline" disabled={field.disabled} onClick={endSale}>
                End sale
            </Button>
        </div>
    );
}
```

```svelte title="resources/js/halogen/components/sale-price.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/svelte';

    let field: CustomFieldProps<null, string> = $props();
    const form = useFormContext()!;
    const price = useFormSelector(form, ({ values }) => Number(values.price));
    const discount = $derived(
        price.current > 0 && field.value ? Math.round((1 - Number(field.value) / price.current) * 100) : 0,
    );

    function endSale() {
        field.onChange(null);
        form.set('sale_ends_at', null);
    }
</script>

<div class="flex items-center gap-2">
    <Input
        id={field.controlId}
        inputmode="decimal"
        value={field.value ?? ''}
        disabled={field.disabled}
        aria-describedby={field.describedBy}
        aria-invalid={Boolean(field.error)}
        onblur={() => field.onBlur?.()}
        oninput={(event) => field.onChange(event.currentTarget.value || null)}
    />
    <span>{discount}%</span>
    <Button type="button" variant="outline" disabled={field.disabled} onclick={endSale}>End sale</Button>
</div>
```

```vue title="resources/js/halogen/components/sale-price.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomFieldProps } from '@halogenhq/core';
import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/vue';
import { computed } from 'vue';

const field = defineProps<CustomFieldProps<null, string>>();
const form = useFormContext()!;
const price = useFormSelector(form, ({ values }) => Number(values.price));
const discount = computed(() =>
    price.value > 0 && field.value ? Math.round((1 - Number(field.value) / price.value) * 100) : 0,
);

function endSale() {
    field.onChange(null);
    form.set('sale_ends_at', null);
}
</script>

<template>
    <div class="flex items-center gap-2">
        <Input
            :id="field.controlId"
            inputmode="decimal"
            :value="field.value ?? ''"
            :disabled="field.disabled"
            :aria-describedby="field.describedBy"
            :aria-invalid="Boolean(field.error)"
            @blur="field.onBlur?.()"
            @value-change="field.onChange($event || null)"
        />
        <span>{{ discount }}%</span>
        <Button type="button" variant="outline" :disabled="field.disabled" @click="endSale">End sale</Button>
    </div>
</template>
```

| On the form | Does |
|---|---|
| `operation` | Is `create`, `edit` or `view`. |
| `get(name)` | Reads the value of a field. |
| `set(name, value)` | Changes a field, as if the user had typed the value. |

Your component doesn't draw again when another field changes. To follow a value, read it with `useFormSelector`, as the example does with the price. In Vue, the result is a computed ref, and in Svelte you read its `current`.

`set` leaves a field alone if the user can't change it, because it is disabled, read-only or hidden, or because the form doesn't have it. The server still validates every value.

Inside a [repeater](../forms/repeater.md), the names are those of the same item. This also works in a layout, in an entry inside a form, and in a [render hook](render-hooks.md) at the start or the end of a form. Everywhere else, `useFormContext` returns `undefined`.

### Reading the panel and the user

`usePanel` returns the panel, with its `path` and `locale` among others. `useAuth` returns the logged-in user as `user`, which is `null` for a guest. In Vue, both are computed refs, and in Svelte you read their `current`. Every kind of component may use them.

### Translating the text

If your component has text of its own, send it in the props as a `Label`. Once you [add the translations](../panels/languages.md), users read it in the language of the panel. Replace placeholders such as `:count` in the component.

## Registering the component

The browser finds your component by its name, which you register in this file. The command creates it for you:

```ts title="resources/js/halogen-extensions.ts" tab="React" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Svelte" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper.svelte'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Vue" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper.vue'));
```

Use the same name as on the server. It can't be the name of one of Halogen's own components.

Your panel loads the built file as an asset module, which also lists the components in it. Add it using the `asset_module` method:

```rs title="src/admin/mod.rs"
.asset_module(
    AssetModule::new(React, "/build/halogen-extensions/extensions.js")
        .components(["StockStepper"]),
)
```

For each component that you write later, register it in the file above and add its name to this list. If a page uses a component that no module lists, or two modules list the same name, the application doesn't start.

### Building the JavaScript

Build the file before you start the application, which checks that it exists:

```shell
npm run build:halogen
```

While you work on a component, run `npm run watch:halogen` instead. It builds the file again after each change.

The command that wrote your first component also added this build to the end of Laravel's `npm run build`, which empties `public/build`. If the `build` script does more than run Vite, the command leaves it alone and tells you what to add:

```json {title="package.json"}
"build": "node prepare.js && vite build --mode staging && npm run build:halogen"
```

Each build empties `public/build/halogen-extensions`, so don't keep other files there. When you deploy, include the whole directory with its `manifest.json`, and restart the application. The panel uses this file to tell browsers when your components have changed.

If your components use Tailwind classes, also [compile a stylesheet](themes.md#compiling-your-own-stylesheet) that includes them.

### Using a library

Your component may use any npm package that runs in a browser, such as one that draws charts. Install it, and import it in your component:

```shell
npm install recharts
```

The build puts the library in the file of the component that imports it, so a page only loads it when it shows that component. A library for your framework runs on the panel's own copy of React, Vue or Svelte.

If you import CSS, or write a `<style>` block in Vue or Svelte, the build collects it in `public/build/halogen-extensions/style.css`. [Load this file](#loading-a-stylesheet) in your panel with the path `/build/halogen-extensions/style.css`.

The build needs Vite 8 or later, which Laravel's starter kits have. Two lines of `vite.halogen.config.ts` make libraries work, so keep them if you change the file:

- `esmExternalRequirePlugin` lists the packages that the panel shares. Many libraries load React or Vue with `require`, which a browser doesn't have, and the plugin turns that into an `import`. Don't list a package in `rolldownOptions.external` too, because the plugin then skips it.
- `define` replaces `process.env.NODE_ENV`, which many libraries read and a browser doesn't have either.

### Loading more than one module

An asset module contains either components for the panel's renderer or [custom elements](custom-elements.md). Its first argument says which. If your panel uses both, add two modules:

```rs title="src/admin/mod.rs"
.asset_module(
    AssetModule::new(React, "/build/halogen-extensions/extensions.js")
        .components(["StockStepper", "StockLevel", "StockLevelEntry"])
        .pages(["Restock"]),
)
.asset_module(
    AssetModule::new(CustomElements, "/halogen/elements.js")
        .components(["LoginHelp"]),
)
```

List the components of [custom pages](../panels/custom-pages.md#custom-pages) with `pages`, and all others with `components`.

A plugin ships its JavaScript inside its own package. See [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin).

### Loading a stylesheet

You may load plain CSS, which doesn't need Tailwind, using the `stylesheet` method. It loads after Halogen's own CSS, so your rules win:

```rs title="src/admin/mod.rs"
.stylesheet("/css/print.css")
```

The path is relative to `public/`. You may also load a stylesheet from another site, if you allow its address in the [content security policy](../production/security.md#csp).

### When a component fails

If a component throws an error or its file doesn't load, the panel shows a short notice in its place, with a **Try again** button. The rest of the page keeps working, so users can still fill in and save the form.

The notice names your component. You find the error in the browser's console, and the window gets it as an `error` event. An error tracker in the browser, such as Sentry, therefore reports it by itself.

## Drawing a column or an entry

A column shows a value in a table, and an entry shows it on the View page. Here, both show how full a shelf is, using the same data:

```rs title="src/admin/components/stock_level.rs"
use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the stock's bar receives, in a cell and in an entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockLevelProps {
    /// Below this many units, the bar shows the warning color.
    pub reorder_at: i32,
    /// The number of units that fills the bar.
    pub full_at: i32,
}

/// The shop reorders below 10 units, and a full shelf holds 100.
pub const LEVELS: StockLevelProps = StockLevelProps {
    reorder_at: 10,
    full_at: 100,
};

pub struct StockLevel;

impl CustomColumn for StockLevel {
    const COMPONENT: &'static str = "StockLevel";
    type Props = StockLevelProps;
    type Value = i32;
}

pub struct StockLevelEntry;

impl CustomEntry for StockLevelEntry {
    const COMPONENT: &'static str = "StockLevelEntry";
    type Props = StockLevelProps;
    type Value = i32;
}
```

Add the column to your table. You may call the [methods that all columns have](../tables/columns.md) on it, such as those for sorting and tooltips:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomColumn;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, Table, TextColumn};

use crate::admin::components::{LEVELS, StockLevel};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            StockLevel::new(Product::stock, LEVELS)
                .label("Stock")
                .sortable()
                .alignment(Alignment::End)
                .description(Product::sku)
                .tooltip_with(|product: &Product| {
                    Some(format!("{} units on the shelf", product.stock))
                }),
        ))
    }
}
```

Then add the entry to the infolist:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomEntry;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::components::{LEVELS, StockLevelEntry};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            StockLevelEntry::new(Product::stock, LEVELS).label("Stock"),
        ))
    }
}
```

Describe the data in the column's schema, then [generate the types](#draw) again:

```json {title="resources/js/halogen/stock-level.schema.json"}
{
  "title": "StockLevelProps",
  "type": "object",
  "properties": { "reorderAt": { "type": "integer" }, "fullAt": { "type": "integer" } },
  "required": ["reorderAt", "fullAt"],
  "additionalProperties": false,
  "$defs": { "StockLevelValue": { "type": "integer" } }
}
```

A column receives your data as `props`, with `column`, `value` and `record`:

```tsx title="resources/js/halogen/components/stock-level.tsx" tab="React" tab-group="renderer"
import type { CustomColumnProps } from '@halogenhq/core';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

export default function StockLevel({ props, value }: CustomColumnProps<StockLevelProps, StockLevelValue>) {
    const { reorderAt, fullAt } = props;
    const units = value ?? 0;

    return <meter aria-label={`${units} units`} value={units} max={fullAt} low={reorderAt} optimum={fullAt} />;
}
```

```svelte title="resources/js/halogen/components/stock-level.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';
    import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

    let { props, value }: CustomColumnProps<StockLevelProps, StockLevelValue> = $props();
    const units = $derived(value ?? 0);
</script>

<meter aria-label="{units} units" value={units} max={props.fullAt} low={props.reorderAt} optimum={props.fullAt}></meter>
```

```vue title="resources/js/halogen/components/stock-level.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomColumnProps } from '@halogenhq/core';
import { computed } from 'vue';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

const { props, value } = defineProps<CustomColumnProps<StockLevelProps, StockLevelValue>>();
const units = computed(() => value ?? 0);
</script>

<template>
    <meter
        :aria-label="`${units} units`"
        :value="units"
        :max="props.fullAt"
        :low="props.reorderAt"
        :optimum="props.fullAt"
    />
</template>
```

An entry receives `props`, `component` and `value`, with the type `CustomEntryProps`. In both, `value` is `null` if the database column is empty.

Your component may also show a value that no database column has, such as one made of two columns. Give `CustomColumn::computed` or `CustomEntry::computed` a name and a function that returns the value from the record. A list can't sort or search by such a column until you name database columns in `sortable_by` and `searchable_by`.

## Drawing a filter

You may write a filter with a control of your own. This slider keeps the products whose stock is between two numbers:

```rs title="src/admin/resources/products.rs"
use halogen::Input;
use halogen::custom::CustomFilter;
use halogen::form::{Form, TextInput};
use halogen::table::{Indicator, Table, TextColumn};
use laravel::db::Builder;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, User};

/// The stock a slider of two thumbs keeps, in units.
#[derive(Input, Serialize, Deserialize)]
pub struct StockBounds {
    pub min: i32,
    pub max: i32,
}

/// What the slider receives besides the filter's props.
#[derive(Serialize)]
pub struct StockSliderProps {
    /// The slider's end, the most units a shelf holds.
    pub most: i32,
}

pub struct StockSlider;

impl CustomFilter for StockSlider {
    const COMPONENT: &'static str = "StockSlider";
    type Props = StockSliderProps;
    type Value = StockBounds;
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name).searchable()])
            .filters([StockSlider::new("stock", StockSliderProps { most: 100 })
                .label("Stock")
                .query_with(
                    |query: Builder<Product>, _user: &User, bounds: &StockBounds| {
                        query
                            .filter(Product::stock.ge(bounds.min))
                            .filter(Product::stock.le(bounds.max))
                    },
                )
                .indicators_with(|bounds: &StockBounds| {
                    let label = format!("{} to {} units", bounds.min, bounds.max);
                    vec![Indicator::new(label).removable()]
                })])
    }
}
```

`query_with` receives what the user chose and narrows the query. Every custom filter needs it. `indicators_with` returns the labels that appear above the table while the filter is on.

By default, users open the filter with the filter button. Call `always_visible` to show it above the table instead. See [Filters](../tables/filters.md) for more.

Your component receives `props`, `filter`, `value`, `onChange` and `labelId`, with the type `CustomFilterProps`:

- Read your data from `props`.
- Call `onChange` with an object whose values are strings, such as `{ min: '10', max: '50' }`. To clear the filter, call it with `undefined`.
- Set the `aria-labelledby` attribute of the control to `labelId`.

The value is part of the page's address, where a user may change it. If the server can't read the value, Halogen ignores this filter and still applies the others.

## Drawing a layout

A layout is a frame around other fields. This one draws the prices of a product inside a shelf tag:

```rs title="src/admin/resources/products.rs"
use halogen::custom::CustomLayout;
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TextColumn};
use serde::Serialize;

use crate::models::{Product, ProductPolicy};

/// What the shelf tag receives besides its slots.
#[derive(Serialize)]
pub struct ShelfTagProps {
    /// The currency the tag prints its prices in.
    pub currency: &'static str,
}

/// A card shaped as the tag on the shop's shelves, around the product's prices.
pub struct ShelfTag;

impl CustomLayout for ShelfTag {
    const COMPONENT: &'static str = "ShelfTag";
    type Props = ShelfTagProps;
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            ShelfTag::new(ShelfTagProps { currency: "USD" })
                .column_span(1)
                .hidden_on(Operation::View)
                .schema((
                    TextInput::new(Product::price).required().prefix("$"),
                    TextInput::new(Product::sale_price).prefix("$"),
                )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

Pass the fields to `schema`. They keep their names and validation, as if the layout weren't there. When the layout is hidden, its fields are hidden too.

By default, a layout is as wide as the form. You may make it narrower using `column_span`, and place it using `column_start` and `column_order`. These methods, and those that show or hide it such as `hidden_on`, work as they do for a [field](../forms/fields.md).

Your component receives your data in `props` and the fields in `slots`, with the type `CustomLayoutProps`. `slots` is a list, in the order that you wrote the fields. In React, each item is an element that you put in your markup. In Vue and Svelte, each item is a component that you draw:

```tsx title="resources/js/halogen/components/shelf-tag.tsx" tab="React" tab-group="renderer"
import type { CustomLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';

export default function ShelfTag({ props, slots }: CustomLayoutProps<{ currency: string }, ReactNode>) {
    return (
        <div className="grid gap-4 border border-dashed p-4">
            <span>{props.currency}</span>
            {slots}
        </div>
    );
}
```

```svelte title="resources/js/halogen/components/shelf-tag.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import type { CustomLayoutProps } from '@halogenhq/core';
    import type { Component } from 'svelte';

    let { props, slots }: CustomLayoutProps<{ currency: string }, Component> = $props();
</script>

<div class="grid gap-4 border border-dashed p-4">
    <span>{props.currency}</span>
    {#each slots as Field, index (index)}
        <Field />
    {/each}
</div>
```

```vue title="resources/js/halogen/components/shelf-tag.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomLayoutProps } from '@halogenhq/core';
import type { Component } from 'vue';

defineProps<CustomLayoutProps<{ currency: string }, Component>>();
</script>

<template>
    <div class="grid gap-4 border border-dashed p-4">
        <span>{{ props.currency }}</span>
        <component :is="field" v-for="(field, index) in slots" :key="index" />
    </div>
</template>
```

## Storing a value in another table

A field usually edits a column of its record. To store its value in another table, implement `RelatedValue`, with one method that loads the value and one that saves it. This one stores the stock at which a product must be ordered again:

```rs title="src/admin/plugins/stock_alerts.rs"
/// The field of a product's reorder point, a number input of the plugin's module.
pub struct ReorderPoint;

impl CustomField for ReorderPoint {
    const COMPONENT: &'static str = "StockAlertsReorderPoint";
    type Props = ();
    type Value = i32;
}

/// Each product's own reorder point, which the plugin keeps in the
/// `stock_alert_reorder_points` table, so that the shop's products need no column for it.
pub struct ReorderPoints;

impl RelatedValue<Product> for ReorderPoints {
    type Value = Option<i32>;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Option<i32>>> {
        let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
        let points: HashMap<i64, i32> = db::table("stock_alert_reorder_points")
            .select(["product_id", "reorder_below"])
            .filter(col("product_id").is_in(&ids))
            .get::<(i64, i32)>()
            .await?
            .into_iter()
            .collect();
        Ok(ids.iter().map(|id| points.get(id).copied()).collect())
    }

    async fn save(
        &self,
        product: &Product,
        value: Option<i32>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let points = db::table("stock_alert_reorder_points")
            .filter(col("product_id").eq(product.id));
        let old: Option<i32> = points.clone().value("reorder_below").await?;
        if old == value {
            return Ok(None);
        }
        match value {
            Some(units) => {
                db::table("stock_alert_reorder_points")
                    .upsert(
                        [values! { product_id: product.id, reorder_below: units }],
                        ["product_id"],
                        ["reorder_below"],
                    )
                    .await?;
            }
            None => {
                points.delete().await?;
            }
        }
        Change::new(old, value).map(Some)
    }
}
```

Create a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) for the table.



`load` receives all the records of a page at once, so that you can read their values with one query. Return one value for each record, in the same order. `save` runs in the same transaction as the record, so both are saved or neither is.

Add the field to your form with a name, the props and the value. The name can't be that of a column or a relationship of the model:

:::warning
The type of the value must implement `Serialize`, `Deserialize` and `JsonSchema`. For a field, it must also implement `FormValue`, and be the `Value` of your component or an `Option` of it.
:::

```rs title="src/admin/resources/products.rs"
ReorderPoint::related("reorder_below", (), ReorderPoints)
    .label("Reorder below")
    .helper_text("Units. Empty for the shop's threshold.")
    .rule(Rule::min_value(1))
    .visible_for(ProductPolicy::create)
    .disabled_when(field(Product::status).eq("archived")),
```

You need a database model for this. A [resource that reads from an API](../resources/custom-data-sources.md) saves all of its values in its own store.

If users choose from a list, use a [checkbox list](../forms/checkbox-list.md#store-related-values) instead. If they type or search for short words, use a [tags input](../forms/tags-input.md#store-related-values). Neither needs JavaScript.

### Knowing who saves and what changed

The next examples edit the tags of a product. `save` returns the old and the new names for the [activity log](../resources/activity-log.md), or `None` if there is nothing to log:

```rs title="src/admin/tag_slugs.rs"
async fn save(
    &self,
    product: &Product,
    slugs: Vec<String>,
    save: &Save<'_>,
) -> laravel::Result<Option<Change>> {
    let before = product.tags().query().get().await?;
    let after = Tag::query().filter(Tag::slug.is_in(slugs)).get().await?;
    let keys: Vec<i64> = after.iter().map(|tag| tag.id).collect();
    product.tags().sync(keys).await?;

    let (before, after) = (names(before), names(after));
    if save.created() || before == after {
        return Ok(None);
    }
    Ok(Some(Change::new(before, after)?))
}
```

Pass the old and the new value to `Change::new`. The last argument of `save` and `check` tells you about the request:

| To read | In code |
|---|---|
| The name of the field, for an error | `field()` |
| Whether the record is new | `created()` in `save`, `creates()` in `check` |
| The user | `user::<User>()`, in `load` and `search` too |
| The language of the page | `locale()`, in `load` too |

`user` returns `None` if the panel's users have another type. In `load`, `search` and `labels`, it also returns `None` outside a request, such as in a job.

### Showing the value in a table

You may show the same value in a text column or a text entry:

```rs title="src/admin/resources/products.rs"
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{Table, TextColumn};

use crate::admin::plugins::ReorderPoints;
use crate::models::{Product, ProductPolicy};

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        TextColumn::related("reorder_below", ReorderPoints)
            .label("Reorder below")
            .placeholder("Default")
            .visible_for(ProductPolicy::create),
    ))
}

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name),
        TextEntry::related::<ReorderPoints>("reorder_below")
            .label("Reorder below")
            .placeholder("Default")
            .visible_for(ProductPolicy::create),
    ))
}
```

The column only uses `load`, but its type must implement the whole trait. It calls it once for all rows, after the table is on the page. Users can't sort or search by this column. In a relation manager or a table widget, the column stays empty.

The entry reads its value from the form, so the form must have a field with the same name.

:::warning
The column doesn't check who may see the form's field. If only some users may, give the column the same `visible_for`.
:::

You may also draw the value with your own component:

```rs title="src/admin/resources/products.rs"
use halogen::custom::{CustomColumn, CustomEntry};
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{Table, TextColumn};

use crate::admin::plugins::ReorderPoints;
use crate::models::{Product, ProductPolicy};

pub struct ReorderMark;

impl CustomColumn for ReorderMark {
    const COMPONENT: &'static str = "ReorderMark";
    type Props = ();
    type Value = i32;
}

pub struct ReorderMarkEntry;

impl CustomEntry for ReorderMarkEntry {
    const COMPONENT: &'static str = "ReorderMarkEntry";
    type Props = ();
    type Value = i32;
}

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        ReorderMark::related("reorder_below", (), ReorderPoints)
            .visible_for(ProductPolicy::create),
    ))
}

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name),
        ReorderMarkEntry::related::<ReorderPoints, _>("reorder_below", ())
            .visible_for(ProductPolicy::create),
    ))
}
```



### Validating the value

To refuse a value, implement `check`:

```rs title="src/admin/tag_slugs.rs"
async fn check(
    &self,
    _product: Option<&Product>,
    slugs: &Vec<String>,
    check: &Check<'_>,
) -> laravel::Result<()> {
    let mut invalid = InvalidInput::new();
    if slugs.len() > self.limit {
        let message = format!("Choose up to {} tags.", self.limit);
        invalid.add(check.field(), message);
    }
    let known = Tag::query()
        .filter(Tag::slug.is_in(slugs.clone()))
        .get()
        .await?;
    for (place, slug) in slugs.iter().enumerate() {
        if !known.iter().any(|tag| tag.slug == *slug) {
            let item = format!("{}.{place}", check.field());
            invalid.add(item, "This tag doesn't exist.");
        }
    }
    if invalid.is_empty() {
        Ok(())
    } else {
        Err(invalid.into())
    }
}
```

Halogen always calls this method before it saves the record. If the field uses [live validation](../forms/validation.md), Halogen also calls it when the user changes the value and leaves the field. The error appears under the field. For an error about one item of a list, add its position to the name of the field.

### Asking your policy

Some changes may be for a few users only, such as removing a customer's signature. Keep the ability in your type as a `RelatedAbility`, which you make with `RelatedAbility::new(ability!(OrderPolicy::clear_signature))`. In `check`, call its `allows` method with the record, and refuse the value if it returns `false`.

Then return the ability from `abilities`. The panel lists it with the others of the resource, and a [role](../users/authorization.md#answering-before-the-policies) can decide it.

### Noticing changes by someone else

Halogen warns users when someone else changed the value while they were editing it. By default, it compares the whole value as JSON. If two different values may mean the same, return what to compare from `version`. Here, the order of the tags doesn't matter:

```rs title="src/admin/tag_slugs.rs"
fn version(&self, slugs: &Vec<String>) -> Value {
    let mut slugs = slugs.clone();
    slugs.sort();
    slugs.into()
}
```

### Searching for options

If there are too many options to send at once, let the component search for them. Set `SEARCHES` to `true`, and implement `search` and `labels`:

```rs title="src/admin/tag_slugs.rs"
const SEARCHES: bool = true;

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
    Ok(tags
        .into_iter()
        .map(|tag| RelatedOption::new(tag.slug, tag.name))
        .collect())
}

async fn labels(
    &self,
    slugs: &[String],
    _read: &Read,
) -> laravel::Result<Vec<RelatedOption>> {
    let tags = Tag::query()
        .filter(Tag::slug.is_in(slugs.to_vec()))
        .get()
        .await?;
    Ok(tags
        .into_iter()
        .map(|tag| RelatedOption::new(tag.slug, tag.name))
        .collect())
}
```

In your component, `options.search(text)` returns the options that match. `options.labels(values)` returns the options of the values that are already saved, for up to 50 values at a time.

Each option has a value and a label. Add a line of text with `description`, and an image with `image`, which takes its URL. To send anything else your component draws, such as the size of a file, use `props`, which takes a value that turns into JSON. To know who searches, call `read.user::<User>()`.

Everyone who finds an option may read its props, so leave out what they shouldn't see.

### Uploading files

Your component may also accept files. Say which ones using `uploads`:

```rs title="src/admin/resources/products.rs"
pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        CertificatesInput::related("certificates", (), Certificates).uploads(
            FileRules::new()
                .accepted_file_types(["application/pdf"])
                .max_size(5_120),
        ),
    ))
}
```

`accepted_file_types` takes MIME types, such as `application/pdf`, or extensions. `max_size` is the largest size in kilobytes of 1,024 bytes. You may also set the smallest size using `min_size`, or accept only images using `image`.

In your component, `upload(file, { signal, onProgress })` sends the file and returns a token. Put the token in the value. When the user saves the form, your code exchanges the token for the file:

```rs title="src/admin/certificates.rs"
/// The safety certificates that the team adds to a product.
pub struct Certificates;

impl RelatedValue<Product> for Certificates {
    type Value = Vec<String>;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        Ok(vec![Vec::new(); products.len()])
    }

    async fn check(
        &self,
        _product: Option<&Product>,
        tokens: &Vec<String>,
        check: &Check<'_>,
    ) -> laravel::Result<()> {
        for (place, token) in tokens.iter().enumerate() {
            if check.upload(token).await?.is_none() {
                let item = format!("{}.{place}", check.field());
                return Err(InvalidInput::new()
                    .with(item, "Upload this file again.")
                    .into());
            }
        }
        Ok(())
    }

    async fn save(
        &self,
        product: &Product,
        tokens: Vec<String>,
        save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let mut names = Vec::new();
        for token in tokens {
            let upload = save.upload(&token).await?;
            let name = laravel::str::random(40);
            let path = format!("certificates/{}/{name}.pdf", product.id);
            let disk = storage::disk("local")?;
            let (undo_disk, undo_path) = (disk.clone(), path.clone());
            save.on_rollback(async move {
                if let Err(error) = undo_disk.delete(&undo_path).await {
                    laravel::report(error);
                }
            });
            disk.write_stream(&path, upload.read().await?.stream)
                .await?;
            names.push(upload.name().to_owned());
        }
        if names.is_empty() {
            return Ok(None);
        }
        Change::new(None::<String>, names).map(Some)
    }
}
```

Call `upload` in both methods:

- In `check`, it only looks at the file, and returns `None` if the token isn't valid. An import has no uploaded files, so it returns `None` there too.
- In `save`, it takes the file. Store the file somewhere else, because Halogen deletes the uploaded copy once the record is saved. If the save fails, the copy stays, and the user can save again.

`name` returns the file's name on the user's device. `read` returns the contents as a stream, so a large file doesn't fill the memory.

If the save fails after you stored the file, the database goes back to how it was, but your file is still on the disk. Delete it in `on_rollback`, which runs in that case. It never runs for a save without a transaction.

### Uploading files in an action

A component in the [modal of an action](../actions/modals.md) may upload files too. The value is a field of the action's input, and it holds the token. This action asks the customer to sign for an order, in a component that draws the signature box:

```rs title="src/admin/actions/sign_for_delivery.rs"
use halogen::custom::CustomField;
use halogen::form::{FileRules, Upload};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::models::{Order, OrderPolicy, User};

/// The box that the customer signs in.
pub struct SignatureBox;

impl CustomField for SignatureBox {
    const COMPONENT: &'static str = "SignatureBox";
    type Props = ();
    type Value = String;
}

#[derive(Input, Serialize, Deserialize)]
pub struct SignInput {
    pub signature: String,
}

#[derive(Action)]
pub struct SignForDelivery;

impl Action for SignForDelivery {
    type Model = Order;
    type User = User;
    type Input = SignInput;

    fn definition(
        definition: ActionDefinition<Order, SignInput>,
    ) -> ActionDefinition<Order, SignInput> {
        definition.schema([SignatureBox::new(SignInput::signature, ())
            .uploads(FileRules::new().image().max_size(512))
            .required()])
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        input: SignInput,
    ) -> laravel::Result<ActionResult> {
        let signature = Upload::take(&input.signature).await?;
        let path = format!("signatures/{}.png", order.id);
        storage::disk("local")?
            .write_stream(&path, signature.read().await?.stream)
            .await?;
        Ok(ActionResult::success("Delivery signed."))
    }
}
```

`Upload::take` returns the file, and shows an error under the field if the token isn't valid. Store the file somewhere else, because Halogen deletes the uploaded copy once the action has run. If the action fails, the copy stays, and the user can run it again.

An action can take files wherever it can have a [file upload](../actions/modals.md#uploading-files).

### Copying and importing the value

When a user [replicates a record](../actions/built-in-actions.md), the copy doesn't have the value by default. To copy it, implement `replicate`:

```rs title="src/admin/tag_slugs.rs"
async fn replicate(
    &self,
    source: &Product,
    copy: &Product,
    _save: &Save<'_>,
) -> laravel::Result<()> {
    let tags = source.tags().query().get().await?;
    let keys: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
    copy.tags().sync(keys).await?;
    Ok(())
}
```

Halogen doesn't call this method if the user may not see or change the field, or if the action leaves the value out with `excluded_attributes`.

An [import](../resources/importing.md) reads the value from one cell of a file. To turn the text of the cell into a value, set `IMPORTS` to `true` and implement `import`:

```rs title="src/admin/tag_slugs.rs"
const IMPORTS: bool = true;

async fn import(
    &self,
    cell: &str,
    _check: &Check<'_>,
) -> laravel::Result<Vec<String>> {
    Ok(split_list(cell, ","))
}
```

In this example, `split_list` splits the cell at each comma. An item in quotes may contain commas, as in `"Tea, coffee", Milk`.

### Checking your settings at startup

If your type has settings that may be wrong, return a message for each problem from `problems`. The application then doesn't start, and prints the messages:

```rs title="src/admin/tag_slugs.rs"
fn problems(&self) -> Vec<String> {
    if self.limit == 0 {
        vec!["the tag limit is 0, so nobody could add a tag".into()]
    } else {
        Vec::new()
    }
}
```

## Testing the component

You may test that the props match the JSON Schema, so that both halves of your component stay the same. Use `assert_custom_props`, as shown in [Testing plugins](../testing/plugins-and-apis.md).

## Available methods

A custom field, column or entry also has the methods of every [field](../forms/fields.md#available-methods), [column](../tables/columns.md#available-methods) or [entry](../infolists/entries.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Field | `CustomField` | Edit a value with your component. |
| Column | `CustomColumn` | Show a value in a table. |
| Entry | `CustomEntry` | Show a value on the view page. |
| Filter | `CustomFilter` | Narrow a list with your component. |
| Layout | `CustomLayout`, with `schema` | Draw a frame around fields. |
| Layout's place | `column_span`, `column_span_full`, `column_start`, `column_order` | Set its width and position in the grid. |
| Computed value | `CustomColumn::computed`, `CustomEntry::computed` | Show what a function returns for a record. |
| Computed column's list | `sortable_by`, `searchable_by` | Sort and search by database columns. |
| Data | `Props`, set in `new` | Send data to the component. |
| Data for the user | `props_with`, on a field | Choose the data on each request. |
| Default | `default` | Fill the field in on the create page. |
| Filter query | `query_with` | Narrow the query with the chosen value. |
| Filter labels | `indicators_with` | Show what the filter keeps. |
| Filter position | `always_visible` | Show the filter above the table. |
| Module | `asset_module` | Load your JavaScript. |
| Module's lists | `components`, `pages` | Name what the JavaScript contains. |
| Stylesheet | `stylesheet` | Load plain CSS after Halogen's. |

### Values in another table

These belong to a value that you [store in another table](#storing-a-value-in-another-table):

| Option | Method | Does |
|---|---|---|
| Field | `CustomField::related` | Edit the value in your component. |
| Panel's own field | `CheckboxList::related`, `TagsInput::related` | Edit the value without JavaScript. |
| Column | `TextColumn::related`, `ImageColumn::related`, `CustomColumn::related` | Show the value in a table. |
| Entry | `TextEntry::related`, `ImageEntry::related`, `CustomEntry::related` | Show the value on the View page. |
| Load and save | `load`, `save` | Read and write your table. |
| Validation | `check` | Refuse a value. |
| Ability | `RelatedAbility`, `abilities` | Ask the policy about the record. |
| Version | `version` | Decide when two values are the same. |
| Search | `SEARCHES`, `search`, `labels`, `RelatedOption` | Send options to the component, or tags to a tags input. |
| Uploads | `uploads`, with `FileRules` | Accept files. |
| Request | `Check`, `Save` and `Read` | Read the field, the user and the language. |
| Change | `Change::new` | Report the old and new value to the activity log. |
| File rules | `accepted_file_types`, `max_size`, `min_size`, `image` | Limit the type and size of the files. |
| Uploaded file | `Check::upload`, `Save::upload`, with `name` and `read` | Look at a file, or take it. |
| File of an action | `Upload::take` | Take a file in the handler of an action. |
| Undo | `Save::on_rollback` | Clean up when a save fails. |
| Copy | `replicate` | Copy the value with its record. |
| Import | `IMPORTS`, `import` | Read the value from a file's cell. |

| Problems | `problems` | Report a setting that is wrong. |
