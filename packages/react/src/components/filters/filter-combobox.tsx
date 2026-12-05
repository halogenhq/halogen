import { http } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import type { ComboboxQueryChangeReason } from '@ui-sdk/react/combobox';
import { useState } from 'react';
import {
    EMPTY_OPTION,
    placeholder,
    searchesServer,
    selectOptions,
    toList,
    type FilterOption,
    type FilterProps,
} from '@/components/filters/filter-select';
import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { useTranslator } from '@/lib/i18n';

/** How long the search waits for the user to stop typing before it asks the server. */
const DEBOUNCE_MS = 200;

/**
 * A `searchable` select filter: a button that opens a search over its choices, with the search field in the popup. A
 * relationship filter searches the related records on the server as the user types. One whose options the page
 * doesn't carry loads the first ones when it opens, and one that preloads them shows those until the user searches.
 */
export function FilterCombobox({ filter, value, onChange, labels, optionsUrl }: FilterProps) {
    const t = useTranslator();
    const multiple = filter.multiple === true;
    const remote = searchesServer(filter);
    const preloaded = filter.options !== undefined;
    const url = `${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`;
    const found = useAsyncOptions<FilterOption>(
        async (search, { signal }) => {
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            const response = await http.getClient().request({
                method: 'get',
                url,
                params: search === '' ? {} : { search },
                headers: { Accept: 'application/json' },
                signal,
            });
            return JSON.parse(response.data) as FilterOption[];
        },
        // A preloaded filter's first options are the page's, which the server needn't find again.
        { debounce: DEBOUNCE_MS, minLength: preloaded ? 1 : 0 },
    );
    const [query, setQuery] = useState('');
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const local = selectOptions(filter, t);
    const all: FilterOption = { value: '', label: placeholder(filter, t) };
    const withAll = (options: FilterOption[]) => (multiple ? options : [all, ...options]);
    const items = withAll(
        remote ? [...local.filter((option) => option.value === EMPTY_OPTION), ...found.items] : local,
    );
    const chosen = toList(value);
    const shown = chosen.map((key) => labels[key] ?? key).join(', ') || all.label;
    const empty =
        found.status === 'loading'
            ? t('forms.fields.select.searching')
            : found.status === 'error'
              ? t('forms.fields.select.failed')
              : t('forms.fields.select.empty');

    const content = (
        <>
            {/* A button named by what it shows, the filter's label and value, so its name holds its label (WCAG 2.5.3). */}
            <ComboboxTrigger
                ref={setButton}
                render={
                    <Button
                        variant="outline"
                        className="w-48 justify-between border-input-border bg-input font-normal"
                    />
                }
            >
                <span className="truncate">{t('table.filters.indicator', { label: filter.label, value: shown })}</span>
            </ComboboxTrigger>
            <ComboboxContent anchor={button}>
                <ComboboxInput
                    autoFocus
                    showTrigger={false}
                    placeholder={t('forms.fields.select.search')}
                    aria-label={filter.label}
                />
                <ComboboxEmpty>{empty}</ComboboxEmpty>
                <ComboboxList>
                    {(option: FilterOption) => (
                        <ComboboxItem key={option.value} value={option.value} label={option.label}>
                            {option.label}
                        </ComboboxItem>
                    )}
                </ComboboxList>
            </ComboboxContent>
        </>
    );
    // The search field is the popup's, so it starts empty at each opening, and the focus goes back to the button.
    const searchProps = {
        items,
        emptyItems: remote && preloaded ? withAll(local) : undefined,
        filter: remote ? (false as const) : undefined,
        status: remote ? found.status : undefined,
        itemToLabel: (key: string) => labels[key] ?? key,
        query,
        onQueryChange: (text: string, details: { reason: ComboboxQueryChangeReason }) => {
            setQuery(text);
            if (remote && details.reason === 'input-change') found.setQuery(text);
        },
        onOpenChange: (open: boolean) => {
            if (!open) return;
            setQuery('');
            if (remote) found.setQuery('');
        },
        onOpenChangeComplete: (open: boolean) => {
            if (!open) button?.focus();
        },
    };

    if (multiple)
        return (
            <Combobox<string, true>
                {...searchProps}
                multiple
                value={chosen}
                onValueChange={(next) => onChange(next.length ? next : undefined)}
            >
                {content}
            </Combobox>
        );

    return (
        <Combobox<string>
            {...searchProps}
            value={chosen[0] ?? ''}
            onValueChange={(next) => {
                const key = next || undefined;
                if (key !== value) onChange(key);
            }}
        >
            {content}
        </Combobox>
    );
}
