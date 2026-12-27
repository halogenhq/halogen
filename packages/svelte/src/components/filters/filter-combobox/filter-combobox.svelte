<script module lang="ts">
    const DEBOUNCE_MS = 200;
</script>

<script lang="ts">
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
    import { useAsyncOptions } from '@ui-sdk/svelte/async-options';
    import { ComboboxTrigger as BareTrigger, type ComboboxQueryChangeReason } from '@ui-sdk/svelte/combobox';
    import { untrack } from 'svelte';
    import type { FilterProps, FilterTrigger } from '@/components/filters/filter-select';
    import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
    import PopupSearch from '@/components/patterns/popup-search.svelte';
    import SelectButton from '@/components/patterns/select.svelte';
    import { Combobox, ComboboxContent, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';
    import { getJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import FilterOptionItem from './filter-option.svelte';
    import VirtualOptions from './virtual-options.svelte';

    let {
        filter,
        value,
        labels: given,
        optionsUrl,
        labelId,
        options,
        popup,
        onChange,
        trigger,
    }: FilterProps<FilterOf<'SelectFilter'>> & { options: FilterOption[] } & { trigger?: FilterTrigger } = $props();

    const t = useTranslator();
    const announcement = useListAnnouncement();
    const multiple = $derived(filter.multiple === true);
    const remote = $derived(searchesServer(filter));
    const preloaded = $derived(filter.options !== undefined);
    const sheet = useIsBelow(() => 'sm');

    const search = useAsyncOptions<FilterOption>(
        (text, { signal }) =>
            getJson<FilterOption[]>(`${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`, {
                params: text === '' ? {} : { search: text },
                signal,
            }),
        // A preloaded filter's first options are the page's, which the server needn't find again.
        { debounce: DEBOUNCE_MS, minLength: untrack(() => preloaded) ? 1 : 0 },
    );

    const found = $derived(search.state);

    let query = $state('');
    let anchor = $state<HTMLElement | null>(null);
    function hold(button: HTMLElement) {
        anchor = button;
        return () => (anchor = null);
    }
    const summaryId = $props.id();

    const withAll = (choices: FilterOption[]) =>
        multiple ? choices : [{ value: '', label: placeholder(filter, t) }, ...choices];
    const items = $derived.by(() => {
        if (!remote) return withAll(options);
        if (query !== '') return found.items;
        return withAll([...options.filter((option) => option.value === EMPTY_OPTION), ...found.items]);
    });
    const virtual = $derived(items.length > VIRTUALIZE_THRESHOLD);
    let rows = $state<VirtualOptions>();

    const chosen = $derived(toList(value));
    // The server names a choice once the list is filtered by it, and a popup's Apply may wait until then.
    let picked = $state.raw<Record<string, string>>({});
    const labels = $derived<Record<string, string>>({ ...picked, ...given });

    const labelOf = (key: string) => items.find((item) => item.value === key)?.label ?? labels[key] ?? key;

    function change(next: string | string[] | null) {
        const kept = next?.length ? next : undefined;
        if (!multiple && kept === value) return;
        picked = Object.fromEntries(toList(kept).map((key) => [key, labelOf(key)]));
        onChange(kept);
    }

    const message = $derived.by(() => {
        if (found.status === 'loading') return t('forms.fields.select.searching');
        return found.status === 'error' ? t('forms.fields.select.failed') : t('forms.fields.select.empty');
    });
    // Beside "All" or what an earlier search found.
    const noted = $derived(
        remote &&
            items.length > 0 &&
            (found.status === 'error' || (found.status === 'loading' && found.items.length === 0 && !preloaded)),
    );

    // The search field is the popup's, so it starts empty at each opening, and the focus goes back to the button.
    const searchProps = $derived({
        items,
        emptyItems: remote && preloaded ? withAll(options) : undefined,
        filter: remote ? (false as const) : undefined,
        status: remote ? found.status : undefined,
        itemToLabel: (key: string) => labels[key] ?? key,
        presentation: sheet.current ? ('sheet' as const) : ('popover' as const),
        query,
        defaultOpen: popup?.defaultOpen,
    });

    function changeQuery(text: string, details: { reason: ComboboxQueryChangeReason }) {
        query = text;
        if (remote && details.reason === 'input-change') search.setQuery(text);
    }

    function changeOpen(open: boolean) {
        popup?.onOpenChange?.(open);
        if (!open) return;
        query = '';
        if (remote) search.setQuery('');
    }

    function finishOpen(open: boolean) {
        if (!open) anchor?.focus();
        popup?.onOpenChangeComplete?.(open);
    }
</script>

<Combobox
    {...searchProps}
    {announcement}
    {multiple}
    value={(multiple ? chosen : (chosen[0] ?? '')) as string}
    onValueChange={change}
    onQueryChange={changeQuery}
    onOpenChange={changeOpen}
    onOpenChangeComplete={finishOpen}
    onHighlight={(_: unknown, { index }: { index: number }) => rows?.reveal(index)}
>
    {#if popup}
        <BareTrigger {@attach hold} aria-label={popup.label}>
            {#snippet render({ props })}
                {@render trigger?.({ props })}
            {/snippet}
        </BareTrigger>
    {:else}
        <!-- A button named by the filter's label above and by what it keeps, which it shows. -->
        <ComboboxTrigger {@attach hold} aria-labelledby={`${labelId} ${summaryId}`}>
            {#snippet render({ props, state, children })}
                <SelectButton
                    {...props}
                    class={cn(props.class as string, value === undefined && 'text-muted-foreground')}
                >
                    {@render children?.(state)}
                </SelectButton>
            {/snippet}
            <span class="truncate" id={summaryId}>{chosenSummary(filter, value, labels, t)}</span>
        </ComboboxTrigger>
    {/if}
    <ComboboxContent
        class={cn(
            'responsive-dialog data-[presentation=sheet]:h-dvh data-[presentation=popover]:max-h-[max(var(--available-height),12rem)]',
            popup && 'w-72',
        )}
        {anchor}
    >
        <PopupSearch
            autofocus={!sheet.current}
            label={t('table.filters.search', { label: filter.label })}
            placeholder={t('table.filters.search', { label: filter.label })}
        />
        <ComboboxEmpty>{message}</ComboboxEmpty>
        {#if virtual}
            <VirtualOptions bind:this={rows} {multiple} />
        {:else}
            <ComboboxList class="group-data-[presentation=sheet]/combobox-content:max-h-none">
                {#snippet children({ items: shown })}
                    {#each shown as FilterOption[] as choice (choice.value)}
                        <FilterOptionItem {choice} {multiple} />
                    {/each}
                {/snippet}
            </ComboboxList>
        {/if}
        {#if noted}
            <ComboboxNote>{message}</ComboboxNote>
        {/if}
    </ComboboxContent>
</Combobox>
