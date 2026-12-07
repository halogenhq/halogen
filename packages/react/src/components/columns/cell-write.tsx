import {
    afterRequests,
    resourceCacheTag,
    withRecordValue,
    type Column,
    type JsonValue,
    type Records,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

/**
 * Writes a value of an editable cell to its record, through the column-update endpoint, and calls `onError` with the
 * field's error when the server refuses the value. A cell without one shows its value, and changes nothing.
 */
export type CellWrite = (value: JsonValue, onError: (message: string) => void) => void;

/**
 * Where an editable cell of a list's row writes: the column-update endpoint of its record, the record's route key and
 * the key's attribute, the resource's slug, whose cache the write invalidates, and the row's version as the latest
 * visit sent it.
 */
export type CellEdit = {
    url: string;
    slug: string;
    keyName: string;
    key: string;
    version: () => string | number | undefined;
};

/**
 * The write of the cells of `column` to `edit`. It waits for the requests in flight, as every write does (see
 * `isRequesting`), then shows its value at once, unless the column is `withoutOptimistic`, until the server saved it,
 * or refused it and the cell rolls back. The page that the write lands back on brings the rows as saved, with their
 * versions.
 */
export function cellWrite(edit: CellEdit, column: Column): CellWrite {
    return (value, onError) =>
        void afterRequests().then(() =>
            router.patch(
                edit.url,
                { value, version: edit.version() ?? null },
                {
                    preserveScroll: true,
                    preserveState: true,
                    invalidateCacheTags: resourceCacheTag(edit.slug),
                    optimistic:
                        column.withoutOptimistic === true
                            ? undefined
                            : (props) => ({
                                  records: withRecordValue(
                                      props.records as Records,
                                      edit.keyName,
                                      edit.key,
                                      column.name,
                                      value,
                                  ),
                              }),
                    onError: (errors) => onError(errors[column.name] ?? Object.values(errors)[0] ?? ''),
                },
            ),
        );
}

/** The write of an editable cell, which clears the error of its last write as it sends another. */
export function useCellWrite(write: CellWrite | null | undefined) {
    const [error, setError] = useState<string>();
    const save = (value: JsonValue) => {
        if (!write) return;
        setError(undefined);
        write(value, setError);
    };
    return { error, save, disabled: !write };
}

/** An editable cell's control, with the error of its last write below it. */
export function CellControl({ error, children }: { error: string | undefined; children: ReactNode }) {
    return (
        <span className="inline-flex flex-col gap-1">
            {children}
            {error && (
                <span role="alert" className="text-xs text-danger">
                    {error}
                </span>
            )}
        </span>
    );
}
