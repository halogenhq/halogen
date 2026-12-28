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
import { fieldUrl } from './field-url';
import type { FieldProps } from './types';
import { requestJson } from './writes';

// What the host's own components receive from the server's `CustomField`, `CustomColumn`, `CustomEntry`,
// `CustomFilter`, `CustomLayout`, `CustomWidget`, `HookComponent` and `CustomPage`: data and callbacks, the same
// whatever renders them.

// json2ts generates the server's `Props` from the component's `<name>.schema.json`. A field's, column's or entry's `V`
// is the server's `Value`, which the same file describes under `$defs`, and which arrives as `null` from a column that
// holds none. Every component receives them as `props`, beside the definition that the server gave its field, column or
// other part.
type Definition<C> = Omit<C, 'props'>;

// The panel renders the label, the helper text and the error around a host's field: the label names the control of the
// ID `controlId`, and `describedBy` is the IDs of the texts that describe it.
export type CustomFieldProps<P = unknown, V = FormDataConvertible> = Omit<
    FieldProps<Definition<CustomField>>,
    'value' | 'onChange' | 'id' | 'ariaDescribedBy'
> & {
    props: P;
    value: V | null;
    onChange: (value: V | null) => void;
    controlId: string;
    describedBy?: string;
    options: FieldOptions;
    upload: FieldUpload;
};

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
// `speakers.photo`, which every item shares. `record` is the route key of the record that the form edits.
/** @internal */
export function fieldOptions(optionsUrl: string, path: string, record?: string): FieldOptions {
    const url = fieldUrl(optionsUrl, path, 'options', record);
    return {
        search: (search) =>
            requestJson<SelectOption[]>({ method: 'get', url, params: search === '' ? undefined : { search } }),
        // Without `values[]` the route searches, and answers its first page.
        labels: async (values) =>
            values.length === 0 ? [] : requestJson<SelectOption[]>({ method: 'get', url, params: { values } }),
    };
}

// The panel renders the entry's label around it.
export type CustomEntryProps<P = unknown, V = unknown> = {
    component: Definition<CustomEntry>;
    props: P;
    value: V | null;
};

export type CustomColumnProps<P = unknown, V = unknown> = {
    column: Definition<CustomColumn>;
    props: P;
    value: V | null;
    record: ResourceRecord;
};

// `onChange` writes the filter's value to the list's query string, which visits itself with it: an object of the fields
// of the server's `Value`, or `undefined` to clear the filter. `labelId` names the control.
export type CustomFilterProps<P = unknown> = {
    filter: Definition<CustomFilter>;
    props: P;
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    labelId: string;
};

// The panel renders the children, one slot each in their order, as the renderer's own nodes `S`.
export type CustomLayoutProps<P = unknown, S = unknown> = {
    component: Definition<CustomLayout>;
    props: P;
    slots: S[];
};

export type CustomWidgetProps<P = unknown> = { widget: Widget; props: P };

// `recordKey` is the row's, in a hook of each row of a table such as `tableRecordActionsAfter`.
export type RenderHookProps<P = unknown> = { props: P; recordKey?: string };

// The panel's layout draws the page's header, with the actions that the user may see.
export type CustomPageProps<P = unknown> = Omit<HostPageProps, 'props'> & { props: P };
