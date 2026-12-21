---
title: "Draw custom fields, columns, entries and hook content"
description: Draw typed application fields, columns, entries, filters, layouts, widgets and hook content, then register and load them in the panel.
type: how-to
related:
  - shared/javascript-core
  - shared/element-contract
  - shared/renderer-contract
prerequisites:
  - shared/schema
---

A custom component draws what is particular to your application, while the panel keeps the field, the table, the filter or the layout around it working as it does for its own components.

Start with your language's [component guide](../rust/extending/custom-components.md): declare the component's props and value on the server, describe them in its `.schema.json`, generate its `.schema.d.ts`, bind it to a form, a table or a filter, and list its name in an asset module. This guide writes the browser's half of Shop's components in React.

## Draw the control

A stock field draws the panel's `Input` primitive. The generated `StockStepperProps` gives it `step`, `StockStepperValue` types the stock that it writes, and the panel draws the label, the helper text and the error around it.

```tsx {title="resources/js/halogen/components/stock-stepper.tsx"}
import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/react';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

export default function StockStepper({
    component, value, onChange, onBlur, id,
    ariaDescribedBy, error, disabled,
}: CustomFieldProps<StockStepperProps, StockStepperValue>) {
    return (
        <Input
            id={id}
            type="number"
            step={component.props.step}
            value={value ?? ''}
            disabled={disabled}
            aria-describedby={ariaDescribedBy}
            aria-invalid={Boolean(error)}
            onBlur={onBlur}
            onChange={(event) => {
                const number = event.currentTarget.valueAsNumber;
                onChange(Number.isNaN(number) ? null : number);
            }}
        />
    );
}
```

`CustomFieldProps<P, V>` types the value as `V | null`, `null` for a field that holds none, and `onChange` takes the same. `onChange` writes the form's state, which is what the form submits: a value kept in the component's own state alone is never sent. `onBlur` marks the field touched and runs its live update on blur. An empty number input writes `null`, since `NaN` isn't JSON.

A field that [offers options](../rust/extending/custom-components.md#offer-options-to-search), such as a plugin's tags, finds them through its `options` prop, a `FieldOptions`, as a select does. `options.search(text)` resolves to a page of the options whose labels match. `options.labels(values)` resolves to those of the values that the field holds outside that page. Each is a `SelectOption`, and both reject for a field that offers none. The object stays the same while the field's route and path do, so an effect can depend on it.

A field that [takes files](../rust/extending/custom-components.md#take-files) sends each through its `upload` prop, a `FieldUpload`. `upload(file, { signal, onProgress })` resolves to the token that the value holds in the file's place, once the panel's upload route has checked the file against the field's rules in `component.upload`. It rejects for a field that takes none, and for a file that breaks a rule, whose message `uploadError` from `@halogenhq/core/upload` reads. The form's save waits for the uploads on their way.

The server decides whether a value is valid: one that doesn't decode as the field's declared value fails the field, with the error under it. The server neither validates nor writes a field that is hidden or disabled for the user, whatever the control sends.

## Register the loader

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
registerHalogenComponent('StockLevel', () => import('./halogen/components/stock-level'));
registerHalogenComponent('StockSlider', () => import('./halogen/components/stock-slider'));
registerHalogenComponent('ShelfTag', () => import('./halogen/components/shelf-tag'));
```

Each name matches the server's declaration and the asset module's list exactly, and its loader returns a module with a default export. The call throws for a built-in component's or filter's name, a name under `Halogen/`, and a name that another component, page or element already has.

## Draw a column or entry

A column receives the record beside its cell's value, which `CustomColumnProps<P, V>` types as `V | null`. Format the value in the component, and fetch no attribute that the record leaves out.

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

export default function StockLevel({ column, value }: CustomColumnProps<StockLevelProps, StockLevelValue>) {
    if (value === null) return null;
    const low = value < column.props.reorderAt;
    return (
        <span className={low ? 'tabular-nums text-warning-text' : 'tabular-nums'}>{value}</span>
    );
}
```

The panel draws a column's tooltip and its description around the component, so the component draws only the value. A column whose `lazy` is `true`, such as one of a [related value](../rust/extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value), gets its values after the rows. Each cell shows the panel's placeholder until the page's `lazyStates` holds the row's value, then the component with that value, `null` included.

An entry takes `CustomEntryProps<P, V>` and reads `component.props` and `value`, and the panel draws its label. A widget takes `CustomWidgetProps<P>`, with its data in `data`. A render hook's component takes `RenderHookProps<P>`, with its data in `props`, and in a hook of each row of a table the row's `recordKey`.

## Draw a filter

A filter's component receives `CustomFilterProps<P>`: its schema as `filter`, with your props in `filter.props`, its `value` in the list's query string, the `onChange` that writes it, and `labelId`, the id of the filter's label above it. `onChange` takes an object of the fields that the server's input reads, or `undefined` to turn the filter off, and the list visits itself with the value. The query string's values are strings.

```tsx {title="resources/js/halogen/components/stock-slider.tsx"}
import type { CustomFilterProps, FilterValue } from '@halogenhq/core';
import { useRef } from 'react';
import type { StockSliderProps } from '../stock-slider.schema';

export default function StockSlider({ filter, value, onChange, labelId }: CustomFilterProps<StockSliderProps>) {
    const min = useRef<HTMLInputElement>(null);
    const max = useRef<HTMLInputElement>(null);
    const bounds: Record<string, FilterValue> = typeof value === 'object' && !Array.isArray(value) ? value : {};
    const most = String(filter.props.most);
    const commit = () => onChange({ min: min.current?.value ?? '0', max: max.current?.value ?? most });

    return (
        <div key={JSON.stringify(bounds)} className="grid gap-2">
            <input
                ref={min}
                type="range"
                min="0"
                max={most}
                defaultValue={typeof bounds.min === 'string' ? bounds.min : '0'}
                aria-labelledby={labelId}
                className="accent-primary"
                onPointerUp={commit}
                onKeyUp={commit}
            />
            <input
                ref={max}
                type="range"
                min="0"
                max={most}
                defaultValue={typeof bounds.max === 'string' ? bounds.max : most}
                aria-labelledby={labelId}
                className="accent-primary"
                onPointerUp={commit}
                onKeyUp={commit}
            />
        </div>
    );
}
```

The thumbs write the bounds when they come to rest rather than on every step, so the list visits once a move. The `key` draws them afresh when the applied value changes, as when the filter's chip or **Reset** turns the filter off. The server applies a value that decodes as the filter's input and drops one that doesn't, and the panel draws the filter's chips from the server's indicators.

## Draw a layout

A layout's component receives `CustomLayoutProps<P, ReactNode>`: its schema as `component`, with your props in `component.props`, and `slots`, the components that it holds, which the panel renders, in their order. It places each in its own markup.

```tsx {title="resources/js/halogen/components/shelf-tag.tsx"}
import type { CustomLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';
import type { ShelfTagProps } from '../shelf-tag.schema';

export default function ShelfTag({ component, slots }: CustomLayoutProps<ShelfTagProps, ReactNode>) {
    return (
        <section
            aria-label={`Prices in ${component.props.currency}`}
            className="grid gap-3 rounded-lg border border-dashed p-4"
        >
            {slots.map((slot, index) => (
                <div key={index} className="min-w-0">
                    {slot}
                </div>
            ))}
        </section>
    );
}
```

Each slot is a field or an entry that the panel draws in full, with its label, its errors and its live updates, and the form validates and saves it with the rest. The panel places the layout in its parent's grid, and hides it and the fields it holds by its schema's visibility, so the component draws only its markup.

Choose a [custom element](custom-elements.md) when one implementation serves every renderer. It receives the same data as properties, and follows the [element contract](element-contract.md#properties) in place of React's props.

## Build and load the module

The generated Vite configuration builds the module in library mode, and keeps external the imports that the panel's import map provides. It keeps `@ui-sdk/*` external too, so a direct import of it fails as the module loads: compose the primitives that `@halogenhq/react` exports.

```shell
npm run build:halogen
```

Deploy the entry, its chunks, its stylesheets and the manifest beside them together. The panel loads the entry before it resolves a page, then each component's chunk on its first use. Keep your components' utility classes in your theme's source scan, which the generated theme lists with `@source`: the module's build adds none of them to the panel's stylesheet.

## Verify the component

For a field, check its label, typing, clearing, blur, the disabled state and a server's validation error, that focus and the caret survive updates, and the field in a narrow modal as well as on a full page. For a column or an entry, check a `null` value beside a full record. For a filter, check the value that a list's URL gives it, its label, and that **Reset** clears it. For a layout, check each slot, and the layout hidden on a page.

A module that fails to load, a name that no module registers and a chunk that fails to load each show a notice of their own in the component's place. The [asset module contract's failures](element-contract.md#failure-behavior) list them.

## See also

- Reference: [Component props](javascript-core.md#contract-and-component-types)
- Reference: [React primitives](javascript-core.md#react)
- Reference: [Asset module contract](element-contract.md#asset-module-contract)
- Testing: [Frontend conformance](write-a-renderer.md#frontend-conformance)
