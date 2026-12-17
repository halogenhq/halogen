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
    SelectOption,
    Widget,
} from './contract.gen';
import type { FieldProps } from './types';
import { requestJson } from './writes';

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
> & { value: V | null; onChange: (value: V | null) => void; options: FieldOptions; upload: FieldUpload };

// What a field that takes files, such as a plugin's media, sends each through: the panel's upload route checks the
// file against the field's `upload`, keeps it for the save, and answers the token that the value holds in the file's
// place. It rejects for a field that takes none, and with the rule's message for a file that breaks one, which
// `uploadError` of `@halogenhq/core/upload` reads. A save waits for the uploads that are on their way.
export type FieldUpload = (
    file: File,
    options?: { signal?: AbortSignal; onProgress?: (progress: number) => void },
) => Promise<string>;

// The options that the server answers for a field that offers them, such as a plugin's tags, as a select's: `search`
// finds a page of those that match, and `labels` gives those of the values that the form holds outside it. Both reject
// for a field that offers none.
export type FieldOptions = {
    search(search: string): Promise<SelectOption[]>;
    labels(values: string[]): Promise<SelectOption[]>;
};

// `path` is the field's in the form's schema, as a select's searches name it: in a list's items, a path such as
// `speakers.photo`, which every item shares.
export function fieldOptions(optionsUrl: string, path: string): FieldOptions {
    const url = `${optionsUrl}/fields/${encodeURIComponent(path)}/options`;
    return {
        search: (search) =>
            requestJson<SelectOption[]>({ method: 'get', url, params: search === '' ? undefined : { search } }),
        // Without `values[]` the route searches, and answers its first page.
        labels: async (values) =>
            values.length === 0 ? [] : requestJson<SelectOption[]>({ method: 'get', url, params: { values } }),
    };
}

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
