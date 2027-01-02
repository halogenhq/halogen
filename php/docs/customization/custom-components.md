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
php artisan make:halogen-component StockStepper
```

It also [adds the component to your panel](#registering-the-component).

For a table column, add `--column`. For an infolist entry, add `--entry`. For a filter or a layout, you write the server half yourself.

The first component also gets a build of its own. The command writes `vite.halogen.config.ts`, adds the scripts that build your components to `package.json`, and prints an `npm install` line with the packages that you still need. Run that line, and not one of your own, since your application's Vite must keep its version.

In Vue, the build needs TypeScript 5 or 6 to read the types of your props. `@halogenhq/vue` brings it, unless your application has another version.

### Describing the field on the server

This stepper receives the number of units that one press adds:

```php title="app/Admin/Components/StockStepper.php"
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Form\CustomField;

final class StockStepper
{
    /** @param Column<Product, int> $column */
    public static function make(Column $column, int $step): CustomField
    {
        return CustomField::make($column, 'StockStepper')->props(['step' => $step]);
    }
}
```

- `StockStepper` in `CustomField::make` is the name that you register the component with.
- `props` takes the data that the component receives. If the component needs no data, leave it out.
- The column's cast says which values the field accepts. This one is an integer, so Halogen refuses text. For a cast of your own, add a [rule](../forms/validation.md).

Users can read the props in their browser, so only send what they may see.

### Adding the field to a form

Add the component to a form like any other field. You may call the [methods that all fields have](../forms/fields.md) on it, such as `label` and `required`:

```php title="app/Admin/ProductResource.php"
use App\Admin\Components\StockStepper;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $product): Form
{
    return Form::make([
        TextInput::make($product->name)->required()->maxLength(255),
        StockStepper::make($product->stock, step: 10)->label('Stock')->required(),
    ]);
}
```

The `Column<Product, int>` comment tells PHPStan which columns the field may edit. It then reports an error for `$product->sku`, which is a string.

### Setting a default value

You may fill in the field on the create page using the `default` method:

```php title="app/Admin/ProductResource.php"
StockStepper::make($product->stock, step: 10)->default(20),
```

### Sending data that depends on the user

You may choose the data for each user in `props` itself, since Halogen builds the form on each request. The form is also built at startup, when there is no user yet. Here one press moves more units for an admin:

```php title="app/Admin/ProductResource.php"
use Illuminate\Support\Facades\Auth;

StockStepper::make($product->stock, step: Auth::user()?->isAdmin() ? 50 : 10)->required(),
```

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

If your component has text of its own, send it in the props as a call to `__()`. Once you [add the translations](../panels/languages.md), users read it in the language of the panel. Replace placeholders such as `:count` in the component.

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

Your panel loads the built file as an asset module, which also lists the components in it. Add it using the `assetModules` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\AssetModule;

->assetModules([
    AssetModule::make('/build/halogen-extensions/extensions.js')->components(['StockStepper']),
]);
```

For each component that you write later, register it in the file above and add its name to this list. If a page uses a component that no module lists, or two modules list the same name, `assertPanelBoots` fails, and so does the panel while `APP_DEBUG` is on.

### Building the JavaScript

Build the file before you open the panel, which checks that it exists:

```shell
npm run build:halogen
```

While you work on a component, run `npm run watch:halogen` instead. It builds the file again after each change.

The command that wrote your first component also added this build to the end of Laravel's `npm run build`, which empties `public/build`. If the `build` script does more than run Vite, the command leaves it alone and tells you what to add:

```json {title="package.json"}
"build": "node prepare.js && vite build --mode staging && npm run build:halogen"
```

Each build empties `public/build/halogen-extensions`, so don't keep other files there. When you deploy, include the whole directory with its `manifest.json`. The panel uses this file to tell browsers when your components have changed.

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

An asset module contains either components for the panel's renderer or [custom elements](custom-elements.md).  If your panel uses both, add two modules:

```php title="app/Providers/AdminPanelProvider.php"
->assetModules([
    AssetModule::make('/build/halogen-extensions/extensions.js')
        ->components(['StockStepper', 'StockLevel', 'StockLevelEntry'])
        ->pages(['Restock']),
    AssetModule::make('/halogen/elements.js')->components(['StockMap']),
]);
```

List the components of [custom pages](../panels/custom-pages.md#custom-pages) with `pages`, and all others with `components`.

A plugin ships its JavaScript inside its own package. See [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin).

### Loading a stylesheet

You may load plain CSS, which doesn't need Tailwind, using the `stylesheet` method. It loads after Halogen's own CSS, so your rules win:

```php title="app/Providers/AdminPanelProvider.php"
->stylesheet('/css/print.css');
```

The path is relative to `public/`. You can't load a stylesheet from another site.

### When a component fails

If a component throws an error or its file doesn't load, the panel shows a short notice in its place, with a **Try again** button. The rest of the page keeps working, so users can still fill in and save the form.

The notice names your component. You find the error in the browser's console, and the window gets it as an `error` event. An error tracker in the browser, such as Sentry, therefore reports it by itself.

## Drawing a column or an entry

A column shows a value in a table, and an entry shows it on the View page. Here, both show how full a shelf is, using the same data:

```php title="app/Admin/Components/StockLevel.php"
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Table\CustomColumn;

final class StockLevel
{
    // The shop reorders below 10 units, and a full shelf holds 100.
    private const array PROPS = ['reorderAt' => 10, 'fullAt' => 100];

    /** @param Column<Product, int> $column */
    public static function column(Column $column): CustomColumn
    {
        return CustomColumn::make($column, 'StockLevel')->props(self::PROPS);
    }

    /** @param Column<Product, int> $column */
    public static function entry(Column $column): CustomEntry
    {
        return CustomEntry::make($column, 'StockLevelEntry')->props(self::PROPS);
    }
}
```

Add the column to your table. You may call the [methods that all columns have](../tables/columns.md) on it, such as those for sorting and tooltips:

```php title="app/Admin/ProductResource.php"
use App\Admin\Components\StockLevel;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Alignment;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name)->searchable(),
        StockLevel::column($product->stock)
            ->label('Stock')
            ->sortable()
            ->alignment(Alignment::End)
            ->description($product->sku)
            ->tooltip('Units on the shelf'),
    ]);
}
```

Then add the entry to the infolist:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

public function infolist(Columns $product): Infolist
{
    return Infolist::make([
        TextEntry::make($product->name),
        StockLevel::entry($product->stock)->label('Stock'),
    ]);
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

Your component may also show a value that no database column has, such as one made of two columns. Give `CustomColumn::computed` or `CustomEntry::computed` a name and a function that returns the value from the record. A list can't sort or search by such a column until you name database columns in `sortableBy` and `searchableBy`.

## Drawing a filter

You may write a filter with a control of your own. This slider keeps the products whose stock is between two numbers:

```php title="app/Admin/StockBounds.php"
use Halogen\Action\Input;

// The units at both ends of the slider.
final class StockBounds implements Input
{
    public function __construct(public int $min, public int $max) {}
}
```

```php title="app/Admin/ProductResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Table\CustomFilter;
use Halogen\Table\Indicator;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name)->searchable(),
    ])->filters([
        CustomFilter::make('stock', 'StockSlider', StockBounds::class)
            ->props(['most' => 100])
            ->label('Stock')
            ->queryUsing(fn (Builder $products, StockBounds $bounds): Builder => $products->whereBetween('stock', [$bounds->min, $bounds->max]))
            ->indicatorsUsing(fn (StockBounds $bounds): array => [
                Indicator::make("{$bounds->min} to {$bounds->max} units")->removable(),
            ]),
    ]);
}
```

`queryUsing` receives what the user chose and narrows the query. Every custom filter needs it. `indicatorsUsing` returns the labels that appear above the table while the filter is on.

By default, users open the filter with the filter button. Call `alwaysVisible` to show it above the table instead. See [Filters](../tables/filters.md) for more.

Your component receives `props`, `filter`, `value`, `onChange` and `labelId`, with the type `CustomFilterProps`:

- Read your data from `props`.
- Call `onChange` with an object whose values are strings, such as `{ min: '10', max: '50' }`. To clear the filter, call it with `undefined`.
- Set the `aria-labelledby` attribute of the control to `labelId`.

The value is part of the page's address, where a user may change it. If the server can't read the value, Halogen ignores this filter and still applies the others.

## Drawing a layout

A layout is a frame around other fields. This one draws the prices of a product inside a shelf tag:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\CustomLayout;
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;

CustomLayout::make('ShelfTag')
    ->props(['currency' => 'USD'])
    ->columnSpan(1)
    ->hiddenOn(Operation::View)
    ->schema([
        TextInput::make($product->price)->prefix('$')->required(),
        TextInput::make($product->sale_price)->prefix('$')->nullable(),
    ]),
```

Pass the fields to `schema`. They keep their names and validation, as if the layout weren't there. When the layout is hidden, its fields are hidden too.

By default, a layout is as wide as the form. You may make it narrower using `columnSpan`, and place it using `columnStart` and `columnOrder`. These methods, and those that show or hide it such as `hiddenOn`, work as they do for a [field](../forms/fields.md).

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

A field usually edits a column of its record. To store its value in another table, extend `RelatedValue`, with one method that loads the value and one that saves it. This one stores the stock at which a product must be ordered again:

```php title="app/Admin/Plugins/ReorderPoints.php"
use App\Models\Product;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

/**
 * Keeps each product's own reorder point in a table of the plugin's, so that the shop's products need no column for it.
 *
 * @extends RelatedValue<Product, int|null>
 */
final class ReorderPoints extends RelatedValue
{
    public function cast(): string
    {
        return 'integer';
    }

    public function load(Collection $records): iterable
    {
        return DB::table('stock_alert_reorder_points')
            ->whereIn('product_id', $records->modelKeys())
            ->pluck('reorder_below', 'product_id');
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $points = DB::table('stock_alert_reorder_points')->where('product_id', $record->id);
        $old = $points->value('reorder_below');
        if ($old === $value) {
            return null;
        }
        $value === null
            ? $points->delete()
            : $points->updateOrInsert(['product_id' => $record->id], ['reorder_below' => $value]);

        return new Change($old, $value);
    }
}
```

Create a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) for the table. Use the ID of the product as its key.

`cast` returns the type of the value, as in the `casts` of a model.

`load` receives all the records of a page at once, so that you can read their values with one query. Return the values by the ID of their record. You may leave out a record without a value. `save` runs in the same transaction as the record, so both are saved or neither is.

Name the field with `input`, since no column holds its value. The name can't be that of a column or a relationship of the model:

```php title="app/Admin/ProductResource.php"
use App\Admin\Plugins\ReorderPoints;
use App\Enums\ProductStatus;
use Halogen\Form\CustomField;

use function Halogen\Form\field;

CustomField::related($product->input('reorder_below'), new ReorderPoints, 'StockAlertsReorderPoint')
    ->label('Reorder below')
    ->helperText("Units. Empty for the shop's threshold.")
    ->rules(['min:1'])
    ->visibleFor('create')
    ->disabledWhen(field($product->status)->eq(ProductStatus::Archived)),
```

The [HTTP API](../ai-and-api/http-api.md) and AI clients also read and write the value. To tell them more about it than its cast does, return a JSON Schema from `schema`.

You need a database model for this. A [resource that reads from an API](../resources/custom-data-sources.md) saves all of its values in its own store.

If users choose from a list, use a [checkbox list](../forms/checkbox-list.md#store-related-values) instead. If they type or search for short words, use a [tags input](../forms/tags-input.md#store-related-values). Neither needs JavaScript.

### Knowing who saves and what changed

The next examples edit the tags of a product. `save` returns the old and the new names for the [activity log](../resources/activity-log.md), or `null` if there is nothing to log:

```php title="app/Admin/TagSlugs.php"
use App\Models\Tag;

public function save(Model $record, mixed $value, Save $save): ?Change
{
    $before = $record->tags()->orderBy('name')->pluck('name')->all();
    $tags = Tag::query()->whereIn('slug', $value)->orderBy('name')->get();
    $record->tags()->sync($tags);
    $after = $tags->pluck('name')->all();

    return $save->created || $before === $after ? null : new Change($before, $after);
}
```

Return the old and the new value in a `Change`. The last argument of `save` and `check` tells you about the field and the record:

| To read | In code |
|---|---|
| The name of the field, for an error | `$save->field`, `$check->field` |
| Whether the record is new | `$save->created`, `$check->creates` |
| The user | `Auth::user()` |
| The language of the page | `app()->getLocale()` |



### Showing the value in a table

You may show the same value in a text column or a text entry:

```php title="app/Admin/ProductResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name),
        TextColumn::loaded('reorder_below', (new ReorderPoints)->load(...))
            ->label('Reorder below')
            ->placeholder('Default')
            ->visibleFor('create'),
    ]);
}

public function infolist(Columns $product): Infolist
{
    return Infolist::make([
        TextEntry::make($product->name),
        TextEntry::loaded('reorder_below', (new ReorderPoints)->load(...))
            ->label('Reorder below')
            ->placeholder('Default')
            ->visibleFor('create'),
    ]);
}
```

The column only uses the `load` method. It calls it once for all rows, after the table is on the page. Users can't sort or search by this column. In a relation manager or a table widget, the values load with the rows.

The entry calls `load` with one record.

:::warning
The column doesn't check who may see the form's field. If only some users may, give the column and the entry the same `visibleFor`.
:::

You may also draw the value with your own component:

```php title="app/Admin/ProductResource.php"
use Halogen\Action\ReplicateAction;
use Halogen\Entries\CustomEntry;
use Halogen\Table\CustomColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name),
        CustomColumn::loaded('reorder_below', 'ReorderMark', (new ReorderPoints)->load(...))
            ->visibleFor('create'),
    ])->recordActions([ReplicateAction::make()]);
}

public function infolist(Columns $product): Infolist
{
    return Infolist::make([
        TextEntry::make($product->name),
        CustomEntry::loaded('reorder_below', 'ReorderMarkEntry', (new ReorderPoints)->load(...))
            ->visibleFor('create'),
    ]);
}
```

A custom column loads its values together with the table, in one call.

### Validating the value

To refuse a value, write a `check` method that throws a `ValidationException`:

```php title="app/Admin/TagSlugs.php"
use Halogen\RelatedValues\Check;
use Illuminate\Validation\ValidationException;

public function check(?Model $record, mixed $value, Check $check): void
{
    $errors = [];
    if (count($value) > $this->limit) {
        $errors[$check->field] = "Choose up to {$this->limit} tags.";
    }
    $known = Tag::query()->whereIn('slug', $value)->pluck('slug');
    foreach ($value as $place => $slug) {
        if (! $known->contains($slug)) {
            $errors["{$check->field}.{$place}"] = "This tag doesn't exist.";
        }
    }
    if ($errors !== []) {
        throw ValidationException::withMessages($errors);
    }
}
```

Halogen always calls this method before it saves the record. If the field uses [live validation](../forms/validation.md), Halogen also calls it when the user changes the value and leaves the field. The error appears under the field. For an error about one item of a list, add its position to the name of the field.

### Asking your policy

Some changes may be for a few users only, such as removing a customer's signature. In `check`, ask `CurrentPanel::allows('clearSignature', $record)`, and refuse the value if it returns `false`.

Then return the ability from `abilities`, with the class of its model. The panel lists it with the others of the resource, and a [role](../users/authorization.md#answering-before-the-policies) can decide it.

### Noticing changes by someone else

Halogen warns users when someone else changed the value while they were editing it. By default, it compares the whole value as JSON. If two different values may mean the same, return what to compare from `version`. Here, the order of the tags doesn't matter:

```php title="app/Admin/TagSlugs.php"
public function version(mixed $value): mixed
{
    sort($value);

    return $value;
}
```

### Searching for options

If there are too many options to send at once, let the component search for them. Implement the `SearchesOptions` interface:

```php title="app/Admin/TagSlugs.php"
public function search(string $search): array
{
    return Tag::query()
        ->whereLike('name', "%{$search}%")
        ->orderBy('name')
        ->limit(20)
        ->pluck('name', 'slug')
        ->all();
}

public function labels(array $values): array
{
    return Tag::query()->whereIn('slug', $values)->pluck('name', 'slug')->all();
}
```

In your component, `options.search(text)` returns the options that match. `options.labels(values)` returns the options of the values that are already saved, for up to 50 values at a time.

An option is a label by its value. To add a line of text or an image, return `Option::make($value, $label)` with its `description` or `image` method. To send anything else your component draws, such as the size of a file, pass an array to `props`. To leave out what the user may not see, ask `CurrentPanel::allows('view', $tag)`, which checks your policy as the panel does.

Everyone who finds an option may read its props, so leave out what they shouldn't see.

### Uploading files

Your component may also accept files. Say which ones using `uploads`:

```php title="app/Admin/ProductResource.php"
use Halogen\RelatedValues\FileRules;

CustomField::related($product->input('certificates'), new Certificates, 'CertificatesInput')
    ->uploads(FileRules::make()->acceptedFileTypes('application/pdf')->maxSize(5_120)),
```

`acceptedFileTypes` takes MIME types, such as `application/pdf`, or extensions. `maxSize` is the largest size in kilobytes of 1,024 bytes. You may also set the smallest size using `minSize`, or accept only images using `image`.

In your component, `upload(file, { signal, onProgress })` sends the file and returns a token. Put the token in the value. When the user saves the form, your code exchanges the token for the file:

```php title="app/Admin/Certificates.php"
use App\Models\Product;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * The safety certificates that the team adds to a product.
 *
 * @extends RelatedValue<Product, list<string>>
 */
final class Certificates extends RelatedValue
{
    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return [];
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        foreach ($value as $place => $token) {
            if ($check->upload($token) === null) {
                throw ValidationException::withMessages(["{$check->field}.{$place}" => 'Upload this file again.']);
            }
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $disk = Storage::disk('local');
        $names = [];
        foreach ($value as $token) {
            $upload = $save->upload($token);
            $path = (string) $disk->putFile("certificates/{$record->id}", $upload->file());
            $save->onRollback(fn () => $disk->delete($path));
            $names[] = $upload->name;
        }

        return $names === [] ? null : new Change(null, $names);
    }
}
```

Call `upload` in both methods:

- In `check`, it only looks at the file, and returns `null` if the token isn't valid. 
- In `save`, it takes the file. Store the file somewhere else, because Halogen deletes the uploaded copy once the record is saved. If the save fails, the copy stays, and the user can save again.

`name` is the file's name on the user's device. `file()` returns the file itself, which `putFile` stores without reading it into memory.

If the save fails after you stored the file, the database goes back to how it was, but your file is still on the disk. Delete it in `onRollback`, which runs in that case. 

### Uploading files in an action

A component in the [modal of an action](../actions/modals.md) may upload files too. The value is a field of the action's input, and it holds the token. This action asks the customer to sign for an order, in a component that draws the signature box:

```php title="app/Admin/Actions/SignInput.php"
use Halogen\Action\Input;

final readonly class SignInput implements Input
{
    public function __construct(public string $signature) {}
}
```

```php title="app/Admin/Actions/SignForDelivery.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\Upload;
use Illuminate\Support\Facades\Storage;

/** @extends Action<Order, SignInput> */
final class SignForDelivery extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(SignInput::class, fn (Columns $input): array => [
            CustomField::make($input->signature, 'SignatureBox')
                ->uploads(FileRules::make()->image()->maxSize(512))
                ->required(),
        ]);
    }

    public function handle(Order $order, SignInput $input): ActionResult
    {
        $signature = Upload::take($input->signature);
        Storage::disk('local')->putFileAs('signatures', $signature->file(), "{$order->id}.png");

        return ActionResult::success('Delivery signed.');
    }
}
```

`Upload::take` returns the file, and shows an error under the field if the token isn't valid. Store the file somewhere else, because Halogen deletes the uploaded copy once the action has run. If the action fails, the copy stays, and the user can run it again.

An action can take files wherever it can have a [file upload](../actions/modals.md#uploading-files).

### Copying and importing the value

When a user [replicates a record](../actions/built-in-actions.md), the copy doesn't have the value by default. To copy it, write a `replicate` method:

```php title="app/Admin/TagSlugs.php"
public function replicate(Model $source, Model $copy, Save $save): void
{
    $copy->tags()->sync($source->tags()->get());
}
```

Halogen doesn't call this method if the user may not see or change the field, or if the action leaves the value out with `excludedAttributes`.

An [import](../resources/importing.md) reads the value from one cell of a file. To turn the text of the cell into a value, implement the `ImportsValue` interface:

```php title="app/Admin/TagSlugs.php"
use Halogen\Support\ListCell;

public function import(string $cell, Check $check): array
{
    return ListCell::split($cell, ',');
}
```

In this example, `ListCell::split` splits the cell at each comma. An item in quotes may contain commas, as in `"Tea, coffee", Milk`.

### Checking your settings at startup

If your type has settings that may be wrong, return a message for each problem from `problems`. The panel then shows the messages as an error while `APP_DEBUG` is on, and `assertPanelBoots` fails:

```php title="app/Admin/TagSlugs.php"
public function problems(): array
{
    return $this->limit === 0 ? ['the tag limit is 0, so nobody could add a tag'] : [];
}
```

## Testing the component

You may test that the props match the JSON Schema, so that both halves of your component stay the same. Use `assertCustomProps` on a page that shows the component, with the component's name and the path of its schema.

Install the package that reads the schema:

```sh
composer require opis/json-schema --dev
```

## Available methods

A custom field, column or entry also has the methods of every [field](../forms/fields.md#available-methods), [column](../tables/columns.md#available-methods) or [entry](../infolists/entries.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Field | `CustomField::make` | Edit a value with your component. |
| Column | `CustomColumn::make` | Show a value in a table. |
| Entry | `CustomEntry::make` | Show a value on the view page. |
| Filter | `CustomFilter::make` | Narrow a list with your component. |
| Layout | `CustomLayout::make`, with `schema` | Draw a frame around fields. |
| Layout's place | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Set its width and position in the grid. |
| Computed value | `CustomColumn::computed`, `CustomEntry::computed` | Show what a function returns for a record. |
| Computed column's list | `sortableBy`, `searchableBy` | Sort and search by database columns. |
| Data | `props` | Send data to the component. |
| Data for the user | `props` | Choose the data on each request. |
| Default | `default` | Fill the field in on the create page. |
| Filter query | `queryUsing` | Narrow the query with the chosen value. |
| Filter labels | `indicatorsUsing` | Show what the filter keeps. |
| Filter position | `alwaysVisible` | Show the filter above the table. |
| Module | `assetModules` | Load your JavaScript. |
| Module's lists | `components`, `pages` | Name what the JavaScript contains. |
| Stylesheet | `stylesheet` | Load plain CSS after Halogen's. |

### Values in another table

These belong to a value that you [store in another table](#storing-a-value-in-another-table):

| Option | Method | Does |
|---|---|---|
| Field | `CustomField::related` | Edit the value in your component. |
| Panel's own field | `CheckboxList::related`, `TagsInput::related` | Edit the value without JavaScript. |
| Column | `TextColumn::loaded`, `ImageColumn::loaded`, `CustomColumn::loaded` | Show the value in a table. |
| Entry | `TextEntry::loaded`, `ImageEntry::loaded`, `CustomEntry::loaded` | Show the value on the View page. |
| Load and save | `cast`, `load`, `save` | Read and write your table. |
| Validation | `check` | Refuse a value. |
| Ability | `CurrentPanel::allows`, `abilities` | Ask the policy about the record. |
| Version | `version` | Decide when two values are the same. |
| Search | `SearchesOptions`, `Option` | Send options to the component, or tags to a tags input. |
| Uploads | `uploads`, with `FileRules::make` | Accept files. |
| Request | `Check` and `Save` | Read the field, the user and the language. |
| Change | `Change` | Report the old and new value to the activity log. |
| File rules | `acceptedFileTypes`, `maxSize`, `minSize`, `image` | Limit the type and size of the files. |
| Uploaded file | `Check::upload`, `Save::upload`, with `name` and `file` | Look at a file, or take it. |
| File of an action | `Upload::take` | Take a file in the handler of an action. |
| Undo | `Save::onRollback` | Clean up when a save fails. |
| Copy | `replicate` | Copy the value with its record. |
| Import | `ImportsValue` | Read the value from a file's cell. |
| Description | `schema` | Tell scripts and AI clients what the value is. |
| Problems | `problems` | Report a setting that is wrong. |
