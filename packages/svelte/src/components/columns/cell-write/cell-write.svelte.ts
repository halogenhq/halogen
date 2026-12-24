import { afterVisits, resourceCacheTag, withRecordPatch, type Column, type Records } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { router } from '@inertiajs/svelte';

// Calls `onError` with the field's error when the server refuses the value. A cell without a write shows its value
// alone.
export type CellWrite = (value: FormDataConvertible, onError: (message: string) => void) => void;

// `version` is the row's as the latest visit sent it, `only` the props that the write reloads, when it reloads some
// alone, and `optionsUrl` serves a relationship select column's options.
export type CellEdit = {
    url: string;
    optionsUrl: string;
    slug: string;
    keyName: string;
    key: string;
    version: () => string | number | undefined;
    only?: string[];
};

// Waits for a write or a visit in flight, as every write does (see `afterVisits`), then shows the value at once, unless
// the column is `withoutOptimistic`, and rolls it back when the server refuses it.
export function cellWrite(edit: CellEdit, column: Column): CellWrite {
    return (value, onError) =>
        void afterVisits().then(() =>
            router.patch(
                edit.url,
                { value, version: edit.version() ?? null },
                {
                    preserveScroll: true,
                    preserveState: true,
                    ...(edit.only && { only: edit.only, preserveUrl: true }),
                    invalidateCacheTags: resourceCacheTag(edit.slug),
                    optimistic:
                        'withoutOptimistic' in column && column.withoutOptimistic === true
                            ? undefined
                            : (props) => ({
                                  records: withRecordPatch(props.records as Records, edit.keyName, edit.key, {
                                      [column.name]: value,
                                  }),
                              }),
                    onError: (errors) => onError(errors[column.name] ?? Object.values(errors)[0] ?? ''),
                },
            ),
        );
}

// Clears the error of the last write as it sends another.
export function useCellWrite(write: () => CellWrite | null | undefined) {
    let error = $state<string>();
    return {
        get error() {
            return error;
        },
        get disabled() {
            return !write();
        },
        save: (value: FormDataConvertible) => {
            const send = write();
            if (!send) return;
            error = undefined;
            send(value, (message) => (error = message));
        },
    };
}
