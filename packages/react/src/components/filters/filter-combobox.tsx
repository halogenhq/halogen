import { http } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import {
    placeholder,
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
import type { Filter } from '@/types';

const optionProps = {
    itemToStringLabel: (option: FilterOption) => option.label,
    itemToStringValue: (option: FilterOption) => option.value,
    isItemEqualToValue: (option: FilterOption, value: FilterOption) => option.value === value.value,
};

/** How long the search waits for the user to stop typing before it asks the server. */
const DEBOUNCE_MS = 200;

/**
 * A `searchable` select filter: a button that opens a search over its choices. A relationship filter whose options
 * the page doesn't carry searches the related records on the server as the user types, and loads the first ones when
 * it opens.
 */
export function FilterCombobox({ filter, value, onChange, labels, optionsUrl }: FilterProps) {
    const t = useTranslator();
    const multiple = filter.multiple === true;
    const remote = searchesServer(filter);
    const url = `${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`;
    const found = useFoundOptions(remote ? url : null);
    const local = selectOptions(filter, t);
    const options = remote ? [...local, ...found.options] : local;
    const chosen = toList(value).map((key) => ({ value: key, label: labels[key] ?? key }));
    const all: FilterOption = { value: '', label: placeholder(filter, t) };
    const shown = chosen.map((option) => option.label).join(', ') || all.label;
    const empty =
        found.status === 'loading'
            ? t('forms.fields.select.searching')
            : found.status === 'failed'
              ? t('forms.fields.select.failed')
              : t('forms.fields.select.empty');

    const content = (
        <>
            <ComboboxTrigger
                render={<Button variant="outline" className="w-48 justify-between font-normal" />}
                aria-label={filter.label}
            >
                <span className="truncate">{t('table.filters.indicator', { label: filter.label, value: shown })}</span>
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput
                    showTrigger={false}
                    placeholder={t('forms.fields.select.search')}
                    aria-label={filter.label}
                />
                <ComboboxEmpty>{empty}</ComboboxEmpty>
                <ComboboxList>
                    {(option: FilterOption) => (
                        <ComboboxItem key={option.value} value={option}>
                            {option.label}
                        </ComboboxItem>
                    )}
                </ComboboxList>
            </ComboboxContent>
        </>
    );
    const searchProps = {
        ...optionProps,
        filter: remote ? null : undefined,
        onOpenChange: (open: boolean) => {
            if (open) found.search('');
        },
        onInputValueChange: (text: string, details: { reason: string }) => {
            if (details.reason === 'input-change' || details.reason === 'input-clear') found.search(text);
        },
    };

    if (multiple)
        return (
            <Combobox
                {...searchProps}
                multiple
                items={options}
                value={chosen}
                onValueChange={(next: FilterOption[]) =>
                    onChange(next.length ? next.map((option) => option.value) : undefined)
                }
            >
                {content}
            </Combobox>
        );

    return (
        <Combobox
            {...searchProps}
            items={[all, ...options]}
            value={chosen[0] ?? all}
            onValueChange={(next: FilterOption | null) => {
                const key = next?.value || undefined;
                if (key !== value) onChange(key);
            }}
        >
            {content}
        </Combobox>
    );
}

/** Whether a filter searches the related records on the server: a relationship filter without the page's options. */
function searchesServer(filter: Filter) {
    return filter.relationship !== undefined && filter.options === undefined;
}

type Found = { options: FilterOption[]; status: 'idle' | 'loading' | 'failed'; search: (text: string) => void };

/** The related records that the filter-options endpoint at `url` finds for the latest search. */
function useFoundOptions(url: string | null): Found {
    const [search, setSearch] = useState<string | null>(null);
    const [options, setOptions] = useState<FilterOption[]>([]);
    const [status, setStatus] = useState<Found['status']>('idle');

    useEffect(() => {
        if (url === null || search === null) return;
        const controller = new AbortController();
        const timer = setTimeout(async () => {
            setStatus('loading');
            try {
                // Inertia's client, which sends the XSRF token and runs the app's request handlers.
                const response = await http.getClient().request({
                    method: 'get',
                    url,
                    params: search === '' ? {} : { search },
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                setOptions(JSON.parse(response.data) as FilterOption[]);
                setStatus('idle');
            } catch {
                if (!controller.signal.aborted) setStatus('failed');
            }
        }, DEBOUNCE_MS);
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [url, search]);

    return { options, status, search: setSearch };
}
