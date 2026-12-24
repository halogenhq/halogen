import type { FormValues } from '@halogenhq/core';

// The line that the filters draw beside the page header's title, or under it. Each label stands in its control, or before
// one that has no place for it, so that the line is as high as a button, and a message under a control takes a line of
// its own.
export const FILTERS_ROW =
    'flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2 [&_[data-halogen-field]>[data-slot=field-label]]:shrink-0 [&_[data-slot=field-error]]:basis-full [&_[data-slot=field-set]>legend]:sr-only [&_[data-slot=field]]:w-auto [&_[data-slot=field]]:flex-row [&_[data-slot=field]]:flex-wrap [&_[data-slot=field]]:items-center [&_[data-slot=field]>*]:w-auto [&_[data-halogen-field=DateTimePicker]]:flex-row [&_[data-halogen-field=DateTimePicker]]:flex-wrap [&_[data-halogen-field=DateTimePicker]]:items-center [&_[data-slot=input-group]]:w-auto [&_[data-slot=input-group]]:max-w-none [&_[data-slot=input-group-control]]:w-27 [&_[data-slot=input-group-control]]:flex-none max-md:[&_[data-slot=input-group-control]]:w-32 [&_[data-slot=input-group-control][role=combobox]]:w-40 [&_[data-slot=select-trigger]]:w-auto! [&_[data-slot=select-trigger]]:max-w-full [&_[data-slot=select-trigger]]:min-w-40';

// An empty filter is left out of the query string, so that its default holds.
export function applied(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}
