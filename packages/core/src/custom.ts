import type { ActionItem, CustomColumn, CustomEntry, CustomField, ResourceRecord, Widget, Width } from './schema.gen';
import type { FieldProps } from './types';

// What the host's own components receive from the server's `CustomField`, `CustomColumn`, `CustomEntry`,
// `CustomWidget`, `HookComponent` and `CustomPage`: data and callbacks, the same whatever renders them.

/** A host's schema with its `props` typed by the server's `Props`, which ts-rs exports beside the asset module. */
type WithProps<C, P> = Omit<C, 'props'> & { props: P };

/**
 * What a host's field control receives, as a built-in field does: the field's schema, its value in the form store and
 * the `onChange` that writes it, the id that its label names, the ids that describe it, its error and whether it is
 * disabled. The panel renders the label, the helper text and the error around it.
 */
export type CustomFieldProps<P = unknown> = FieldProps<WithProps<CustomField, P>>;

/** What a host's entry receives: the entry's schema and the record's value. The panel renders its label around it. */
export type CustomEntryProps<P = unknown> = { component: WithProps<CustomEntry, P>; value: unknown };

/** What a host's table cell receives: its column's schema, the record's value and the record. */
export type CustomColumnProps<P = unknown> = {
    column: WithProps<CustomColumn, P>;
    value: unknown;
    record: ResourceRecord;
};

/** What a host's widget receives: its schema, and its `CustomWidget`'s props as `data`. */
export type CustomWidgetProps<P = unknown> = { widget: Widget; data: P };

/** What a host's render hook component receives from its `HookComponent`: its `Props`. */
export type RenderHookProps<P = unknown> = { props: P };

/**
 * What a host's page component receives from its `CustomPage`: the page's title, its content's width, the actions in its
 * header that the user may see, which the panel's layout draws, and its `Props`.
 */
export type CustomPageProps<P = unknown> = {
    title: string;
    maxContentWidth?: Width | null;
    headerActions: ActionItem[];
    props: P;
};
