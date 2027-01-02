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

It also [adds the component to your panel](#registering-the-component).

For a table column, add `--column`. For an infolist entry, add `--entry`. For a filter or a layout, you write the server half yourself.

The first component also gets a build of its own. The command writes `vite.halogen.config.ts`, adds the scripts that build your components to `package.json`, and prints an `npm install` line with the packages that you still need. Run that line, and not one of your own, since your application's Vite must keep its version.

In Vue, the build needs TypeScript 5 or 6 to read the types of your props. `@halogenhq/vue` brings it, unless your application has another version.

### Describing the field on the server

This stepper receives the number of units that one press adds:

```go title="admin/stock_stepper.go"
import "halogenhq.dev/halogen/form"

// StockStepperProps is what the StockStepper control receives besides its
// field's props.
type StockStepperProps struct {
	// Step is how many units one press of a button adds or takes away.
	Step int `json:"step"`
}

// StockStepper returns the form field of field, a stock count, whose
// control the StockStepper component draws.
func StockStepper(field *int, props StockStepperProps) *form.CustomField {
	return form.NewCustomField(field, "StockStepper").Props(props)
}

```

- `StockStepper` is the name that you register the component with.
- `Props` takes the data that the component receives. Add `json` tags to its fields, so that JavaScript reads them in camelCase. If the component needs no data, leave `Props` out.
- The type of the parameter is the type of the value. For a column that may be empty, use `**int`.

Users can read the props in their browser, so only send what they may see.

### Adding the field to a form

Add the component to a form like any other field. You may call the [methods that all fields have](../forms/fields.md) on it, such as `Label` and `Required`:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form steps a product's stock by ten.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				StockStepper(&p.Stock, StockStepperProps{Step: 10}).
					Label("Stock").
					Required().
					LiveOnBlur(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

The function takes an `*int`, so your code doesn't compile if you pass `&p.SKU`, which is a string.

### Setting a default value

You may fill in the field on the create page using the `Default` method:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// StockForm starts a product with 20 units in stock.
func StockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		StockStepper(&p.Stock, StockStepperProps{Step: 10}).Default(20),
	)
}

```

### Sending data that depends on the user

You may choose the data for each user in a function, using the `PropsFunc` method. `auth.User` returns the user who opens the form. Here one press moves more units for an admin:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// RestockForm lets an admin move more units with one press.
func RestockForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		StockStepper(&p.Stock, StockStepperProps{Step: 10}).
			PropsFunc(func(ctx context.Context) (any, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return StockStepperProps{Step: 50}, nil
				}

				return StockStepperProps{Step: 10}, nil
			}),
	)
}

```

Halogen uses the data of `Props` where there is no user, such as in the panel's startup check.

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

If your component has text of its own, send it in the props as an `i18n.Label`. Once you [add the translations](../panels/languages.md), users read it in the language of the panel. Replace placeholders such as `:count` in the component.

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

Your panel loads the built file as an asset module, which also lists the components in it. Add it using the `AssetModules` method:

```go title="admin/panel.go"
AssetModules(halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
	Components("StockStepper"))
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

```go title="admin/panel.go"
AssetModules(
	halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
		Components("StockStepper", "StockLevel", "StockLevelEntry").
		Pages("Restock"),
	halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
		Components("LoginHelp"),
)
```

List the components of [custom pages](../panels/custom-pages.md#custom-pages) with `Pages`, and all others with `Components`.

A plugin ships its JavaScript inside its own package. See [Building a Plugin](../plugins/build-a-plugin.md#adding-javascript-to-the-plugin).

### Loading a stylesheet

You may load plain CSS, which doesn't need Tailwind, using the `Stylesheet` method. It loads after Halogen's own CSS, so your rules win:

```go title="admin/panel.go"
Stylesheet("/css/print.css")
```

The path is relative to `public/`. You may also load a stylesheet from another site, if you allow its address in the [content security policy](../production/security.md#csp).

### When a component fails

If a component throws an error or its file doesn't load, the panel shows a short notice in its place, with a **Try again** button. The rest of the page keeps working, so users can still fill in and save the form.

The notice names your component. You find the error in the browser's console, and the window gets it as an `error` event. An error tracker in the browser, such as Sentry, therefore reports it by itself.

## Drawing a column or an entry

A column shows a value in a table, and an entry shows it on the View page. Here, both show how full a shelf is, using the same data:

```go title="admin/stock_level.go"
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

// StockLevelProps is what the stock's bar receives, in a cell and in an
// entry.
type StockLevelProps struct {
	// ReorderAt is the number of units below which the bar shows the
	// warning color.
	ReorderAt int `json:"reorderAt"`
	// FullAt is the number of units that fills the bar.
	FullAt int `json:"fullAt"`
}

// The shop reorders below 10 units, and a full shelf holds 100.
var levels = StockLevelProps{ReorderAt: 10, FullAt: 100}

// StockLevel returns the column of field, a stock count, whose cells the
// StockLevel component draws.
func StockLevel(field *int) *table.CustomColumn {
	return table.NewCustomColumn(field, "StockLevel").Props(levels)
}

// StockLevelEntry returns the entry of field, a stock count, that the
// StockLevelEntry component draws.
func StockLevelEntry(field *int) *entries.CustomEntry {
	return entries.NewCustomEntry(field, "StockLevelEntry").Props(levels)
}

```

Add the column to your table. You may call the [methods that all columns have](../tables/columns.md) on it, such as those for sorting and tooltips:

```go title="admin/products.go"

// StockTable draws each product's stock as a bar at the end of its cell.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		StockLevel(&p.Stock).
			Label("Stock").
			Sortable().
			Alignment(schema.AlignmentEnd).
			Description(&p.SKU).
			TooltipFunc(func(_ context.Context, p *models.Product) string {
				return fmt.Sprintf("%d units on the shelf", p.Stock)
			}),
	)
}

```

Then add the entry to the infolist:

```go title="admin/products.go"

// StockInfolist draws the same bar after the product's name.
func StockInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		StockLevelEntry(&p.Stock).Label("Stock"),
	)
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

Your component may also show a value that no database column has, such as one made of two columns. Give `table.NewComputedCustomColumn` or `entries.NewComputedCustomEntry` a name and a function that returns the value from the record. A list can't sort or search by such a column until you name database columns in `SortableBy` and `SearchableBy`.

Your component's data may also [depend on the user](#sending-data-that-depends-on-the-user), using the same `PropsFunc` method.

## Drawing a filter

You may write a filter with a control of your own. This slider keeps the products whose stock is between two numbers:

```go title="admin/products.go"
import (
	"context"
	"fmt"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StockBounds is the stock that a slider of two thumbs keeps, in units.
type StockBounds struct {
	Min int `json:"min"`
	Max int `json:"max"`
}

// StockSliderProps is what the slider receives besides the filter's props.
type StockSliderProps struct {
	// Most is the slider's end, the most units that a shelf holds.
	Most int `json:"most"`
}

// StockBetween keeps the products whose stock lies between the slider's
// thumbs.
func StockBetween() *table.CustomFilter[StockBounds] {
	return table.NewCustomFilter[StockBounds]("stock", "StockSlider").
		Props(StockSliderProps{Most: 100}).
		Label("Stock").
		QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User, bounds *StockBounds) (*model.Builder[models.Product], error) {
			return query.Where("stock", ">=", bounds.Min).Where("stock", "<=", bounds.Max), nil
		}).
		IndicatorsFunc(func(_ context.Context, bounds *StockBounds) []*table.Indicator {
			label := fmt.Sprintf("%d to %d units", bounds.Min, bounds.Max)
			return []*table.Indicator{table.NewIndicator(label).Removable()}
		})
}

// FilteredProducts offers the slider above the list.
func FilteredProducts(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Searchable()).Filters(StockBetween())
}

```

`QueryFunc` receives what the user chose and narrows the query. Every custom filter needs it. `IndicatorsFunc` returns the labels that appear above the table while the filter is on.

By default, users open the filter with the filter button. Call `AlwaysVisible` to show it above the table instead. See [Filters](../tables/filters.md) for more.

Your component receives `props`, `filter`, `value`, `onChange` and `labelId`, with the type `CustomFilterProps`:

- Read your data from `props`.
- Call `onChange` with an object whose values are strings, such as `{ min: '10', max: '50' }`. To clear the filter, call it with `undefined`.
- Set the `aria-labelledby` attribute of the control to `labelId`.

The value is part of the page's address, where a user may change it. If the server can't read the value, Halogen ignores this filter and still applies the others.

## Drawing a layout

A layout is a frame around other fields. This one draws the prices of a product inside a shelf tag:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShelfTagProps is what the shelf tag receives besides its slots.
type ShelfTagProps struct {
	// Currency is the one the tag prints its prices in.
	Currency string `json:"currency"`
}

// ShelfTag returns a card shaped as the tag on the shop's shelves, around
// components.
func ShelfTag(props ShelfTagProps, components ...form.Component) *form.CustomLayout {
	return form.NewCustomLayout("ShelfTag", components...).Props(props)
}

// PricesForm frames a product's prices in the tag.
func PricesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		ShelfTag(ShelfTagProps{Currency: "USD"},
			form.NewTextInput(&p.Price).Prefix("$").Required(),
			form.NewTextInput(&p.SalePrice).Prefix("$"),
		).
			ColumnSpan(1).
			HiddenOn(schema.OperationView),
	)
}

```

Pass the fields after the name. They keep their names and validation, as if the layout weren't there. When the layout is hidden, its fields are hidden too.

By default, a layout is as wide as the form. You may make it narrower using `ColumnSpan`, and place it using `ColumnStart` and `ColumnOrder`. These methods, and those that show or hide it such as `HiddenOn`, work as they do for a [field](../forms/fields.md).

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

A field usually edits a column of its record. To store its value in another table, implement `form.RelatedValue`, with one method that loads the value and one that saves it. This one stores the stock at which a product must be ordered again:

```go title="admin/plugins/reorder_points.go"
import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ReorderPoints keeps each product's own reorder point in the plugin's
// stock_alert_reorder_points table, so that the shop's products need no
// column for it.
type ReorderPoints struct{}

type reorderPoint struct {
	ProductID    int64 `db:"product_id"`
	ReorderBelow int   `db:"reorder_below"`
}

// Load returns the reorder point of each of products, nil for one without.
func (ReorderPoints) Load(ctx context.Context, products []*models.Product) ([]*int, error) {
	ids := make([]int64, len(products))
	for i, product := range products {
		ids[i] = product.ID
	}
	points, err := db.Table("stock_alert_reorder_points").WhereIn("product_id", ids).Get[reorderPoint](ctx)
	if err != nil {
		return nil, err
	}
	units := make(map[int64]int, len(points))
	for _, point := range points {
		units[point.ProductID] = point.ReorderBelow
	}
	loaded := make([]*int, len(products))
	for i, id := range ids {
		if below, ok := units[id]; ok {
			loaded[i] = &below
		}
	}

	return loaded, nil
}

// Save writes product's reorder point, and deletes it for nil.
func (ReorderPoints) Save(ctx context.Context, product *models.Product, value *int, _ *form.Save) (*form.Change, error) {
	points := db.Table("stock_alert_reorder_points").WhereEq("product_id", product.ID)
	held, err := points.Pluck[int](ctx, "reorder_below")
	if err != nil {
		return nil, err
	}
	var old *int
	if len(held) > 0 {
		old = &held[0]
	}
	if old == nil && value == nil || old != nil && value != nil && *old == *value {
		return nil, nil
	}
	if value == nil {
		_, err = points.Delete(ctx)
	} else {
		_, err = db.Table("stock_alert_reorder_points").Upsert(ctx,
			[]db.Values{{"product_id": product.ID, "reorder_below": *value}},
			[]string{"product_id"},
			[]string{"reorder_below"},
		)
	}
	if err != nil {
		return nil, err
	}

	return &form.Change{Old: old, New: value}, nil
}

```

Create a [migration](../plugins/build-a-plugin.md#keep-a-products-reorder-point) for the table.



`Load` receives all the records of a page at once, so that you can read their values with one query. Return one value for each record, in the same order. `Save` runs in the same transaction as the record, so both are saved or neither is.

Add a field for the value to your model, with the tag `db:"-"` because it isn't a column. Then pass a pointer to it:

```go title="admin/products.go"
form.NewRelatedCustomField[models.Product](&p.ReorderBelow, "StockAlertsReorderPoint", plugins.ReorderPoints{}).
	Label("Reorder below").
	HelperText("Units. Empty for the shop's threshold.").
	Rules(rule.Min(1)).
	VisibleFor(policies.CreateProduct).
	DisabledWhen(form.Field(&p.Status).Eq(models.ProductStatusArchived)),
```

You need a database model for this. A [resource that reads from an API](../resources/custom-data-sources.md) saves all of its values in its own store.

If users choose from a list, use a [checkbox list](../forms/checkbox-list.md#store-related-values) instead. If they type or search for short words, use a [tags input](../forms/tags-input.md#store-related-values). Neither needs JavaScript.

### Knowing who saves and what changed

The next examples edit the tags of a product. `Save` returns the old and the new names for the [activity log](../resources/activity-log.md), or `nil` if there is nothing to log:

```go title="admin/tag_slugs.go"

// Save links product to the tags of slugs in place of those that it had.
func (TagSlugs) Save(ctx context.Context, product *models.Product, slugs []string, save *form.Save) (*form.Change, error) {
	before, err := tagsOf(ctx, product)
	if err != nil {
		return nil, err
	}
	after, err := db.Table("tags").WhereIn("slug", slugs).Pluck[int64](ctx, "id")
	if err != nil {
		return nil, err
	}
	if err := tagProduct(ctx, product, after); err != nil {
		return nil, err
	}

	old, err := tagNames(ctx, before)
	if err != nil {
		return nil, err
	}
	names, err := tagNames(ctx, after)
	if err != nil || save.Created || slices.Equal(old, names) {
		return nil, err
	}

	return &form.Change{Old: old, New: names}, nil
}

```

Return the old and the new value in a `form.Change`. The last argument of `Save` and `Check` tells you about the field and the record, and the context tells you about the request:

| To read | In code |
|---|---|
| The name of the field, for an error | `Field` |
| Whether the record is new | `Created` in `Save`, `Creates` in `Check` |
| The user | `auth.User[models.User](ctx)` |
| The language of the page | `i18n.Locale(ctx)` |



### Showing the value in a table

You may show the same value in a text column or a text entry:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// ReorderTable lists each product with its reorder point.
func ReorderTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

// ReorderInfolist shows the reorder point that the form's field holds.
func ReorderInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewRelatedTextEntry(&p.ReorderBelow).
			Label("Reorder below").
			Placeholder("Default").
			VisibleFor(policies.CreateProduct),
	)
}

```

The column only uses the `Load` method, which is the `form.RelatedLoader` interface. It calls it once for all rows, after the table is on the page. Users can't sort or search by this column. In a relation manager or a table widget, the column stays empty.

The entry reads its value from the form, so the form must have a field with the same name.

:::warning
The column doesn't check who may see the form's field. If only some users may, give the column the same `VisibleFor`.
:::

You may also draw the value with your own component:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// MarkedTable draws each product's reorder point with ReorderMark.
func MarkedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedCustomColumn[models.Product, *int]("reorder_below", "ReorderMark", plugins.ReorderPoints{}).
			VisibleFor(policies.CreateProduct),
	)
}

// MarkedInfolist draws the same value with ReorderMarkEntry.
func MarkedInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewRelatedCustomEntry(&p.ReorderBelow, "ReorderMarkEntry").
			VisibleFor(policies.CreateProduct),
	)
}

```



### Validating the value

To refuse a value, implement `form.RelatedChecker`:

```go title="admin/tag_slugs.go"

// Check refuses more tags than the limit, and a slug that no tag has.
func (t TagSlugs) Check(ctx context.Context, _ *models.Product, slugs []string, check *form.Check) error {
	var invalid validation.Errors
	if len(slugs) > t.Limit {
		invalid.Add(check.Field, fmt.Sprintf("Choose up to %d tags.", t.Limit))
	}
	known, err := db.Table("tags").WhereIn("slug", slugs).Pluck[string](ctx, "slug")
	if err != nil {
		return err
	}
	for place, slug := range slugs {
		if !slices.Contains(known, slug) {
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, place), "This tag doesn't exist.")
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

```

Halogen always calls this method before it saves the record. If the field uses [live validation](../forms/validation.md), Halogen also calls it when the user changes the value and leaves the field. The error appears under the field. For an error about one item of a list, add its position to the name of the field.

### Asking your policy

Some changes may be for a few users only, such as removing a customer's signature. Keep the ability in your type as a `form.RelatedAbility`, which you make by passing one from `ability.NewRecord` to `form.NewRelatedAbility`. In `Check`, call its `Allows` method with the record, and refuse the value if it returns `false`.

Then return the ability from `Abilities`, the method of `form.RelatedAuthorizer`. The panel lists it with the others of the resource, and a [role](../users/authorization.md#answering-before-the-policies) can decide it.

### Noticing changes by someone else

Halogen warns users when someone else changed the value while they were editing it. By default, it compares the whole value as JSON. If two different values may mean the same, return what to compare from `Version`, the method of `form.RelatedVersioner`. Here, the order of the tags doesn't matter:

```go title="admin/tag_slugs.go"

// Version compares the slugs whatever their order.
func (TagSlugs) Version(slugs []string) any {
	return slices.Sorted(slices.Values(slugs))
}

```

### Searching for options

If there are too many options to send at once, let the component search for them. Implement `form.RelatedSearcher`:

```go title="admin/tag_slugs.go"

type tagOption struct {
	Name string `db:"name"`
	Slug string `db:"slug"`
}

// Search returns the first 20 tags whose name contains search.
func (TagSlugs) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	tags, err := db.Table("tags").WhereContains("name", search).OrderBy("name").Limit(20).Get[tagOption](ctx)

	return tagOptions(tags), err
}

// Labels returns the options of slugs.
func (TagSlugs) Labels(ctx context.Context, slugs []string) ([]schema.SelectOption, error) {
	tags, err := db.Table("tags").WhereIn("slug", slugs).Get[tagOption](ctx)

	return tagOptions(tags), err
}

func tagOptions(tags []tagOption) []schema.SelectOption {
	options := make([]schema.SelectOption, len(tags))
	for i, tag := range tags {
		options[i] = schema.SelectOption{Value: tag.Slug, Label: tag.Name}
	}

	return options
}

```

In your component, `options.search(text)` returns the options that match. `options.labels(values)` returns the options of the values that are already saved, for up to 50 values at a time.

Each option has a value and a label. Add a line of text in its `Description` field, and the URL of an image in its `Image` field. To send anything else your component draws, such as the size of a file, put a value that turns into JSON in `Props`.

Everyone who finds an option may read its props, so leave out what they shouldn't see.

### Uploading files

Your component may also accept files. Say which ones using `Uploads`:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// CertificatesForm takes PDF files of up to 5 MB.
func CertificatesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewRelatedCustomField[models.Product](&p.Certificates, "CertificatesInput", Certificates{}).
			Uploads(form.NewFileRules().
				AcceptedFileTypes("application/pdf").
				MaxSize(5_120)),
	)
}

```

`AcceptedFileTypes` takes MIME types, such as `application/pdf`, or extensions. `MaxSize` is the largest size in kilobytes of 1,024 bytes. You may also set the smallest size using `MinSize`, or accept only images using `Image`.

In your component, `upload(file, { signal, onProgress })` sends the file and returns a token. Put the token in the value. When the user saves the form, your code exchanges the token for the file:

```go title="admin/certificates.go"
import (
	"context"
	"fmt"

	laravel "go.laravel.com"
	"go.laravel.com/storage"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// Certificates are the safety certificates that the team adds to a product.
type Certificates struct{}

// Load starts each form without files.
func (Certificates) Load(_ context.Context, products []*models.Product) ([][]string, error) {
	return make([][]string, len(products)), nil
}

// Check refuses a token whose file is gone.
func (Certificates) Check(ctx context.Context, _ *models.Product, tokens []string, check *form.Check) error {
	for place, token := range tokens {
		upload, err := check.Upload(ctx, token)
		if err != nil {
			return err
		}
		if upload == nil {
			var invalid validation.Errors
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, place), "Upload this file again.")
			return &web.InputError{Fields: invalid}
		}
	}

	return nil
}

// Save stores each file in the product's directory.
func (Certificates) Save(ctx context.Context, product *models.Product, tokens []string, save *form.Save) (*form.Change, error) {
	var names []string
	for _, token := range tokens {
		name, err := storeCertificate(ctx, product, token, save)
		if err != nil {
			return nil, err
		}
		names = append(names, name)
	}
	if len(names) == 0 {
		return nil, nil
	}

	return &form.Change{New: names}, nil
}

func storeCertificate(ctx context.Context, product *models.Product, token string, save *form.Save) (string, error) {
	upload, err := save.Upload(ctx, token)
	if err != nil {
		return "", err
	}
	file, err := upload.Open(ctx)
	if err != nil {
		return "", err
	}
	defer func() { _ = file.Close() }()

	disk := storage.Use("local")
	path := fmt.Sprintf("certificates/%d/%s.pdf", product.ID, str.Random(40))
	save.OnRollback(func(ctx context.Context) {
		if err := disk.Delete(ctx, path); err != nil {
			laravel.Report(ctx, err)
		}
	})

	return upload.Name(), disk.WriteStream(ctx, path, file)
}

```

Call `Upload` in both methods:

- In `Check`, it only looks at the file, and returns `nil` if the token isn't valid. An import has no uploaded files, so it returns `nil` there too.
- In `Save`, it takes the file. Store the file somewhere else, because Halogen deletes the uploaded copy once the record is saved. If the save fails, the copy stays, and the user can save again.

`Name` returns the file's name on the user's device. `Open` returns the contents as a stream, so a large file doesn't fill the memory. Close the stream when you are done.

If the save fails after you stored the file, the database goes back to how it was, but your file is still on the disk. Delete it in `OnRollback`, which runs in that case. It never runs for a save without a transaction.

### Uploading files in an action

A component in the [modal of an action](../actions/modals.md) may upload files too. The value is a field of the action's input, and it holds the token. This action asks the customer to sign for an order, in a component that draws the signature box:

```go title="admin/sign_for_delivery.go"
import (
	"context"
	"fmt"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// SignInput holds the token of the signature that the customer draws.
type SignInput struct {
	Signature string `json:"signature"`
}

// SignForDelivery keeps the customer's signature for an order.
type SignForDelivery struct{}

// Definition asks for the signature in a component of the application.
func (SignForDelivery) Definition(d *action.Definition[models.Order, SignInput]) *action.Definition[models.Order, SignInput] {
	return d.Schema(func(in *SignInput) []form.Component {
		return []form.Component{
			form.NewCustomField(&in.Signature, "SignatureBox").
				Uploads(form.NewFileRules().Image().MaxSize(512)).
				Required(),
		}
	})
}

// Authorize lets those who ship the order take its signature.
func (SignForDelivery) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle stores the signature beside the order.
func (SignForDelivery) Handle(ctx context.Context, order *models.Order, _ *models.User, input SignInput) (*action.Result, error) {
	signature, err := form.TakeUpload(ctx, input.Signature)
	if err != nil {
		return nil, err
	}
	file, err := signature.Open(ctx)
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	if err := storage.Use("local").WriteStream(ctx, fmt.Sprintf("signatures/%d.png", order.ID), file); err != nil {
		return nil, err
	}

	return action.Success("Delivery signed."), nil
}

```

`form.TakeUpload` returns the file, and shows an error under the field if the token isn't valid. Store the file somewhere else, because Halogen deletes the uploaded copy once the action has run. If the action fails, the copy stays, and the user can run it again.

An action can take files wherever it can have a [file upload](../actions/modals.md#uploading-files).

### Copying and importing the value

When a user [replicates a record](../actions/built-in-actions.md), the copy doesn't have the value by default. To copy it, implement `form.RelatedReplicator`:

```go title="admin/tag_slugs.go"

// Replicate links replica to the tags of source.
func (TagSlugs) Replicate(ctx context.Context, source, replica *models.Product, _ *form.Save) error {
	tags, err := tagsOf(ctx, source)
	if err != nil {
		return err
	}

	return tagProduct(ctx, replica, tags)
}

```

Halogen doesn't call this method if the user may not see or change the field, or if the action leaves the value out with `ExcludedAttributes`.

An [import](../resources/importing.md) reads the value from one cell of a file. To turn the text of the cell into a value, implement `form.RelatedImporter`:

```go title="admin/tag_slugs.go"

// Import reads the slugs between the cell's commas.
func (TagSlugs) Import(_ context.Context, cell string) ([]string, error) {
	return imports.SplitList(cell, ","), nil
}

```

In this example, `imports.SplitList` splits the cell at each comma. An item in quotes may contain commas, as in `"Tea, coffee", Milk`.

### Checking your settings at startup

If your type has settings that may be wrong, return a message for each problem from a method named `Problems`. The application then doesn't start, and prints the messages:

```go title="admin/tag_slugs.go"

// Problems refuses a limit that leaves no room for a tag.
func (t TagSlugs) Problems() []string {
	if t.Limit == 0 {
		return []string{"the tag limit is 0, so nobody could add a tag"}
	}

	return nil
}

```

## Testing the component

You may test that the props match the JSON Schema, so that both halves of your component stay the same. Use `halogentest.AssertCustomProps`, as shown in [Testing plugins](../testing/plugins-and-apis.md).

## Available methods

A custom field, column or entry also has the methods of every [field](../forms/fields.md#available-methods), [column](../tables/columns.md#available-methods) or [entry](../infolists/entries.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Field | `form.NewCustomField` | Edit a value with your component. |
| Column | `table.NewCustomColumn` | Show a value in a table. |
| Entry | `entries.NewCustomEntry` | Show a value on the view page. |
| Filter | `table.NewCustomFilter` | Narrow a list with your component. |
| Layout | `form.NewCustomLayout` | Draw a frame around fields. |
| Layout's place | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | Set its width and position in the grid. |
| Computed value | `table.NewComputedCustomColumn`, `entries.NewComputedCustomEntry` | Show what a function returns for a record. |
| Computed column's list | `SortableBy`, `SearchableBy` | Sort and search by database columns. |
| Data | `Props` | Send data to the component. |
| Data for the user | `PropsFunc` | Choose the data on each request. |
| Default | `Default` | Fill the field in on the create page. |
| Filter query | `QueryFunc` | Narrow the query with the chosen value. |
| Filter labels | `IndicatorsFunc` | Show what the filter keeps. |
| Filter position | `AlwaysVisible` | Show the filter above the table. |
| Module | `AssetModules` | Load your JavaScript. |
| Module's lists | `Components`, `Pages` | Name what the JavaScript contains. |
| Stylesheet | `Stylesheet` | Load plain CSS after Halogen's. |

### Values in another table

These belong to a value that you [store in another table](#storing-a-value-in-another-table):

| Option | Method | Does |
|---|---|---|
| Field | `form.NewRelatedCustomField` | Edit the value in your component. |
| Panel's own field | `form.NewRelatedCheckboxList`, `form.NewRelatedTagsInput` | Edit the value without JavaScript. |
| Column | `table.NewRelatedTextColumn`, `table.NewRelatedImageColumn`, `table.NewRelatedCustomColumn` | Show the value in a table. |
| Entry | `entries.NewRelatedTextEntry`, `entries.NewRelatedImageEntry`, `entries.NewRelatedCustomEntry` | Show the value on the View page. |
| Load and save | `Load`, `Save` | Read and write your table. |
| Validation | `RelatedChecker` | Refuse a value. |
| Ability | `form.NewRelatedAbility`, `RelatedAuthorizer` | Ask the policy about the record. |
| Version | `RelatedVersioner` | Decide when two values are the same. |
| Search | `RelatedSearcher` | Send options to the component, or tags to a tags input. |
| Uploads | `Uploads`, with `form.NewFileRules` | Accept files. |
| Request | `Check` and `Save` | Read the field, the user and the language. |
| Change | `form.Change` | Report the old and new value to the activity log. |
| File rules | `AcceptedFileTypes`, `MaxSize`, `MinSize`, `Image` | Limit the type and size of the files. |
| Uploaded file | `Check.Upload`, `Save.Upload`, with `Name` and `Open` | Look at a file, or take it. |
| File of an action | `form.TakeUpload` | Take a file in the handler of an action. |
| Undo | `Save.OnRollback` | Clean up when a save fails. |
| Copy | `RelatedReplicator` | Copy the value with its record. |
| Import | `RelatedImporter` | Read the value from a file's cell. |

| Problems | `Problems` | Report a setting that is wrong. |
