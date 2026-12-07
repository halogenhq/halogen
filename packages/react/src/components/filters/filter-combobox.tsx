import { afterWrites } from '@halogenhq/core';
import {
    chosenSummary,
    EMPTY_OPTION,
    placeholder,
    searchesServer,
    toList,
    VIRTUALIZE_THRESHOLD,
    type FilterOption,
} from '@halogenhq/core/filters';
import { http } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { ComboboxList as ListPrimitive, type ComboboxQueryChangeReason } from '@ui-sdk/react/combobox';
import { cn } from 'cn';
import { useId, useLayoutEffect, useRef, useState, type RefObject } from 'react';
import { CHECKBOX_ITEM, CheckboxMark, type FilterProps } from '@/components/filters/filter-select';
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
import { useIsBelow } from '@/components/patterns/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

/** How long the search waits for the user to stop typing before it asks the server. */
const DEBOUNCE_MS = 200;

/** The rows a virtualized list renders beyond each edge of its view, so that a quick scroll shows no gap. */
const OVERSCAN = 4;

/**
 * A select filter that searches its choices, in a field above them in its popup, or in the header of a sheet that
 * fills the screen on a phone: a `searchable` one, one with more choices than a glance takes in, and a relationship
 * filter, which searches the related records on the server as the user types. One whose options the page doesn't carry
 * loads the first ones when it opens, and one that preloads them shows those until the user searches; a search waits
 * for a save in flight (see `afterWrites`). A `multiple` one chooses several with a checkbox each. A long list renders
 * only the rows in view.
 */
export function FilterCombobox({
    filter,
    value,
    onChange,
    labels,
    optionsUrl,
    labelId,
    options,
}: FilterProps & { options: FilterOption[] }) {
    const t = useTranslator();
    const multiple = filter.multiple === true;
    const remote = searchesServer(filter);
    const preloaded = filter.options !== undefined;
    const sheet = useIsBelow('sm');
    const url = `${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`;
    const found = useAsyncOptions<FilterOption>(
        async (search, { signal }) => {
            await afterWrites();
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
    const summaryId = useId();
    const all: FilterOption = { value: '', label: placeholder(filter, t) };
    const withAll = (choices: FilterOption[]) => (multiple ? choices : [all, ...choices]);
    const items = withAll(
        remote ? [...options.filter((option) => option.value === EMPTY_OPTION), ...found.items] : options,
    );
    const virtual = items.length > VIRTUALIZE_THRESHOLD;
    const scroller = useRef<HTMLDivElement>(null);
    const [scrollTop, setScrollTop] = useState(0);
    const row = useRowHeight(scroller, virtual);
    const chosen = toList(value);
    const empty =
        found.status === 'loading'
            ? t('forms.fields.select.searching')
            : found.status === 'error'
              ? t('forms.fields.select.failed')
              : t('forms.fields.select.empty');

    const option = (choice: FilterOption, index?: number) => (
        <ComboboxItem
            key={choice.value}
            value={choice.value}
            label={choice.label}
            index={index}
            className={cn(multiple && CHECKBOX_ITEM, index !== undefined && 'absolute inset-x-0 h-(--control-h)')}
            style={index !== undefined ? { top: index * row } : undefined}
        >
            {multiple && <CheckboxMark />}
            <span className="truncate">{choice.label}</span>
        </ComboboxItem>
    );

    const content = (
        <>
            {/* A button named by the filter's label above and by what it keeps, which it shows. */}
            <ComboboxTrigger
                ref={setButton}
                aria-labelledby={`${labelId} ${summaryId}`}
                render={
                    <Button
                        variant="outline"
                        className={cn(
                            'w-full justify-between border-input bg-transparent dark:bg-input/30 font-normal',
                            value === undefined && 'text-muted-foreground',
                        )}
                    />
                }
            >
                <span id={summaryId} className="truncate">
                    {chosenSummary(filter, value, labels, t)}
                </span>
            </ComboboxTrigger>
            <ComboboxContent
                anchor={button}
                className="data-[presentation=sheet]:h-[calc(100dvh-var(--spacing)*4)] data-[presentation=sheet]:max-h-none data-[presentation=sheet]:w-full data-[presentation=sheet]:max-w-none data-[presentation=sheet]:rounded-b-none"
            >
                <ComboboxInput
                    autoFocus={!sheet}
                    showTrigger={false}
                    placeholder={t('table.filters.search', { label: filter.label })}
                    aria-label={t('table.filters.search', { label: filter.label })}
                />
                <ComboboxEmpty>{empty}</ComboboxEmpty>
                {virtual ? (
                    <ListPrimitive
                        ref={scroller}
                        onScroll={(event) => setScrollTop(event.currentTarget.scrollTop)}
                        className="relative max-h-72 overflow-y-auto overscroll-contain p-1 group-data-[presentation=sheet]/combobox-content:max-h-none group-data-[presentation=sheet]/combobox-content:flex-1"
                    >
                        {(state) => {
                            const shown = state.items as FilterOption[];
                            const height = scroller.current?.clientHeight ?? 288;
                            const start = Math.max(0, Math.floor(scrollTop / row) - OVERSCAN);
                            const end = Math.min(shown.length, Math.ceil((scrollTop + height) / row) + OVERSCAN);
                            return (
                                <div className="relative" style={{ height: shown.length * row }}>
                                    {shown.slice(start, end).map((choice, offset) => option(choice, start + offset))}
                                </div>
                            );
                        }}
                    </ListPrimitive>
                ) : (
                    <ComboboxList className="group-data-[presentation=sheet]/combobox-content:max-h-none">
                        {(choice: FilterOption) => option(choice)}
                    </ComboboxList>
                )}
            </ComboboxContent>
        </>
    );
    // The search field is the popup's, so it starts empty at each opening, and the focus goes back to the button.
    const searchProps = {
        items,
        emptyItems: remote && preloaded ? withAll(options) : undefined,
        filter: remote ? (false as const) : undefined,
        status: remote ? found.status : undefined,
        itemToLabel: (key: string) => labels[key] ?? key,
        presentation: sheet ? ('sheet' as const) : ('popover' as const),
        query,
        onQueryChange: (text: string, details: { reason: ComboboxQueryChangeReason }) => {
            setQuery(text);
            if (remote && details.reason === 'input-change') found.setQuery(text);
        },
        onOpenChange: (open: boolean) => {
            if (!open) return;
            setQuery('');
            setScrollTop(0);
            if (remote) found.setQuery('');
        },
        onOpenChangeComplete: (open: boolean) => {
            if (!open) button?.focus();
        },
        // A virtualized list scrolls the highlighted row into its view, which renders it.
        onHighlight: virtual
            ? (_: string | null, { index }: { index: number }) => {
                  const list = scroller.current;
                  if (!list || index < 0) return;
                  const top = index * row;
                  if (top < list.scrollTop) list.scrollTop = top;
                  else if (top + row > list.scrollTop + list.clientHeight)
                      list.scrollTop = top + row - list.clientHeight;
              }
            : undefined,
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

/** The height of a virtualized list's rows: the first rendered row's, or the control height until one renders. */
function useRowHeight(scroller: RefObject<HTMLDivElement | null>, virtual: boolean) {
    const [row, setRow] = useState(36);
    useLayoutEffect(() => {
        if (!virtual) return;
        const measured = scroller.current?.querySelector<HTMLElement>('[role="option"]')?.offsetHeight;
        if (measured && measured !== row) setRow(measured);
    });
    return row;
}
