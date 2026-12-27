import {
    chosenSummary,
    EMPTY_OPTION,
    placeholder,
    searchesServer,
    toList,
    VIRTUALIZE_THRESHOLD,
    type FilterOf,
    type FilterOption,
} from '@halogenhq/core/filters';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import {
    ComboboxList as ListPrimitive,
    ComboboxTrigger as BareTrigger,
    type ComboboxQueryChangeReason,
} from '@ui-sdk/react/combobox';
import { useCallback, useId, useRef, useState } from 'react';
import { CHECKBOX_ITEM, CheckboxMark, type FilterProps } from '@/components/filters/filter-select';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import { PopupSearch } from '@/components/patterns/popup-search';
import { SelectButton } from '@/components/patterns/select';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

const DEBOUNCE_MS = 200;

// Beyond each edge of the view, so that a quick scroll shows no gap.
const OVERSCAN = 4;

export function FilterCombobox({
    filter,
    value,
    onChange,
    labels: given,
    optionsUrl,
    labelId,
    options,
    popup,
}: FilterProps<FilterOf<'SelectFilter'>> & { options: FilterOption[] }) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const multiple = filter.multiple === true;
    const remote = searchesServer(filter);
    const preloaded = filter.options !== undefined;
    const sheet = useIsBelow('sm');
    const url = `${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`;
    const found = useAsyncOptions<FilterOption>(
        (search, { signal }) => getJson<FilterOption[]>(url, { params: search === '' ? {} : { search }, signal }),
        // A preloaded filter's first options are the page's, which the server needn't find again.
        { debounce: DEBOUNCE_MS, minLength: preloaded ? 1 : 0 },
    );
    const [query, setQuery] = useState('');
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const summaryId = useId();
    const all: FilterOption = { value: '', label: placeholder(filter, t) };
    const withAll = (choices: FilterOption[]) => (multiple ? choices : [all, ...choices]);
    const items = !remote
        ? withAll(options)
        : query === ''
          ? withAll([...options.filter((option) => option.value === EMPTY_OPTION), ...found.items])
          : found.items;
    const virtual = items.length > VIRTUALIZE_THRESHOLD;
    const scroller = useRef<HTMLDivElement>(null);
    const [scrollTop, setScrollTop] = useState(0);
    const [row, setRow] = useState(36);
    // A virtualized list's rows are as high as the density's controls, which each row that shows tells.
    const measure = useCallback((option: HTMLElement | null) => {
        if (option?.offsetHeight) setRow(option.offsetHeight);
    }, []);
    const chosen = toList(value);
    // The server names a choice once the list is filtered by it, and a popup's Apply may wait until then.
    const [picked, setPicked] = useState<Record<string, string>>({});
    const labels = { ...picked, ...given };
    const choose = (keys: string[]) =>
        setPicked(
            Object.fromEntries(
                keys.map((key) => [key, items.find((item) => item.value === key)?.label ?? labels[key] ?? key]),
            ),
        );
    const message =
        found.status === 'loading'
            ? t('forms.fields.select.searching')
            : found.status === 'error'
              ? t('forms.fields.select.failed')
              : t('forms.fields.select.empty');

    // Beside "All" or what an earlier search found.
    const noted =
        remote &&
        items.length > 0 &&
        (found.status === 'error' || (found.status === 'loading' && found.items.length === 0 && !preloaded));

    const option = (choice: FilterOption, index?: number) => (
        <ComboboxItem
            key={choice.value}
            ref={index === undefined ? undefined : measure}
            value={choice.value}
            label={choice.label}
            index={index}
            className={cn(multiple && CHECKBOX_ITEM, index !== undefined && 'absolute inset-x-0 h-8')}
            style={index !== undefined ? { top: index * row } : undefined}
        >
            {multiple && <CheckboxMark />}
            <span className="truncate">{choice.label}</span>
        </ComboboxItem>
    );

    const content = (
        <>
            {popup ? (
                <BareTrigger ref={setButton} aria-label={popup.label} render={popup.trigger} />
            ) : (
                // A button named by the filter's label above and by what it keeps, which it shows.
                <ComboboxTrigger
                    ref={setButton}
                    aria-labelledby={`${labelId} ${summaryId}`}
                    render={<SelectButton className={cn(value === undefined && 'text-muted-foreground')} />}
                >
                    <span id={summaryId} className="truncate">
                        {chosenSummary(filter, value, labels, t)}
                    </span>
                </ComboboxTrigger>
            )}
            <ComboboxContent
                anchor={button}
                className={cn(
                    'responsive-dialog data-[presentation=sheet]:h-dvh data-[presentation=popover]:max-h-[max(var(--available-height),12rem)]',
                    popup && 'w-72',
                )}
            >
                <PopupSearch
                    autoFocus={!sheet}
                    label={t('table.filters.search', { label: filter.label })}
                    placeholder={t('table.filters.search', { label: filter.label })}
                />
                <ComboboxEmpty>{message}</ComboboxEmpty>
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
                {noted && <ComboboxNote>{message}</ComboboxNote>}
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
        defaultOpen: popup?.defaultOpen,
        onOpenChange: (open: boolean) => {
            popup?.onOpenChange?.(open);
            if (!open) return;
            setQuery('');
            setScrollTop(0);
            if (remote) found.setQuery('');
        },
        onOpenChangeComplete: (open: boolean) => {
            if (!open) button?.focus();
            popup?.onOpenChangeComplete?.(open);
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
                announcement={announcement}
                multiple
                value={chosen}
                onValueChange={(next) => {
                    choose(next);
                    onChange(next.length ? next : undefined);
                }}
            >
                {content}
            </Combobox>
        );

    return (
        <Combobox<string>
            {...searchProps}
            announcement={announcement}
            value={chosen[0] ?? ''}
            onValueChange={(next) => {
                const key = next || undefined;
                if (key === value) return;
                choose(key ? [key] : []);
                onChange(key);
            }}
        >
            {content}
        </Combobox>
    );
}
