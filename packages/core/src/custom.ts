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

/**
 * A host's schema with its `props` typed by the server's `Props`, whose TypeScript json2ts generates from the
 * component's `<name>.schema.json` beside it. A field's, column's or entry's `V` is the server's `Value`, which the
 * same file describes under `$defs`, and which arrives as `null` from a column that holds none.
 */
type WithProps<C, P> = Omit<C, 'props'> & { props: P };

/**
 * What a host's field control receives, as a built-in field does: the field's schema, its state in the form store and
 * the `onChange` that writes it, the id that its label names, the ids that describe it, its error and whether it is
 * disabled. The panel renders the label, the helper text and the error around it.
 */
export type CustomFieldProps<P = unknown, V = FormDataConvertible> = Omit<
    FieldProps<WithProps<CustomField, P>>,
    'value' | 'onChange'
> & { value: V | null; onChange: (value: V | null) => void };

/** What a host's entry receives: the entry's schema and the record's value. The panel renders its label around it. */
export type CustomEntryProps<P = unknown, V = unknown> = { component: WithProps<CustomEntry, P>; value: V | null };

/** What a host's table cell receives: its column's schema, the record's value and the record. */
export type CustomColumnProps<P = unknown, V = unknown> = {
    column: WithProps<CustomColumn, P>;
    value: V | null;
    record: ResourceRecord;
};

/**
 * What a host's filter control receives: its filter's schema, its value in the list's query string, the `onChange` that
 * writes it, an object of the fields of the server's `Value`, or `undefined` to clear the filter, and the id of the
 * filter's label above it, which names its control. The list visits itself with each value it writes.
 */
export type CustomFilterProps<P = unknown> = {
    filter: WithProps<CustomFilter, P>;
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    labelId: string;
};

/**
 * What a host's layout receives: its schema, and its children, which the panel renders, one slot each in their order,
 * as the renderer's own nodes `S`. The component places them in its own markup.
 */
export type CustomLayoutProps<P = unknown, S = unknown> = { component: WithProps<CustomLayout, P>; slots: S[] };

/** What a host's widget receives: its schema, and its `CustomWidget`'s props as `data`. */
export type CustomWidgetProps<P = unknown> = { widget: Widget; data: P };

/**
 * What a host's render hook component receives from its `HookComponent`: its `Props`, and in a hook of each row of a
 * table, such as `tableRecordActionsAfter`, the row's record's route key.
 */
export type RenderHookProps<P = unknown> = { props: P; recordKey?: string };

/**
 * What a host's page component receives from its `CustomPage`: the shared props, the page's title, its content's width,
 * the actions in its header that the user may see, which the panel's layout draws, and its `Props`.
 */
export type CustomPageProps<P = unknown> = WithProps<HostPageProps, P>;
