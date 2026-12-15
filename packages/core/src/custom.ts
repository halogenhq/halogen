import type { FormDataConvertible } from '@inertiajs/core';
import type {
    CustomColumn,
    CustomEntry,
    CustomField,
    CustomFilter,
    CustomLayout,
    FilterValue,
    HostPageProps,
    ResourceRecord,
    Widget,
} from './contract.gen';
import type { FieldProps } from './types';

// What the host's own components receive from the server's `CustomField`, `CustomColumn`, `CustomEntry`,
// `CustomFilter`, `CustomLayout`, `CustomWidget`, `HookComponent` and `CustomPage`: data and callbacks, the same
// whatever renders them.

// json2ts generates the server's `Props` from the component's `<name>.schema.json`. A field's, column's or entry's `V`
// is the server's `Value`, which the same file describes under `$defs`, and which arrives as `null` from a column that
// holds none.
type WithProps<C, P> = Omit<C, 'props'> & { props: P };

// The panel renders the label, the helper text and the error around a host's field.
export type CustomFieldProps<P = unknown, V = FormDataConvertible> = Omit<
    FieldProps<WithProps<CustomField, P>>,
    'value' | 'onChange'
> & { value: V | null; onChange: (value: V | null) => void };

// The panel renders the entry's label around it.
export type CustomEntryProps<P = unknown, V = unknown> = { component: WithProps<CustomEntry, P>; value: V | null };

export type CustomColumnProps<P = unknown, V = unknown> = {
    column: WithProps<CustomColumn, P>;
    value: V | null;
    record: ResourceRecord;
};

// `onChange` writes the filter's value to the list's query string, which visits itself with it: an object of the fields
// of the server's `Value`, or `undefined` to clear the filter. `labelId` names the control.
export type CustomFilterProps<P = unknown> = {
    filter: WithProps<CustomFilter, P>;
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    labelId: string;
};

// The panel renders the children, one slot each in their order, as the renderer's own nodes `S`.
export type CustomLayoutProps<P = unknown, S = unknown> = { component: WithProps<CustomLayout, P>; slots: S[] };

// `data` is the `CustomWidget`'s props.
export type CustomWidgetProps<P = unknown> = { widget: Widget; data: P };

// `recordKey` is the row's, in a hook of each row of a table such as `tableRecordActionsAfter`.
export type RenderHookProps<P = unknown> = { props: P; recordKey?: string };

// The panel's layout draws the page's header, with the actions that the user may see.
export type CustomPageProps<P = unknown> = WithProps<HostPageProps, P>;
