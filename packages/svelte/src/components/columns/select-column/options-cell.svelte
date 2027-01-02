<script lang="ts">
    import type { ResourceRecord, SelectColumn } from '@halogenhq/core';
    import type { CellWrite } from '@halogenhq/core/table';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { SelectTrigger } from '@ui-sdk/svelte/select';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
    import PopupSearch from '@/components/patterns/popup-search.svelte';
    import { Combobox, ComboboxContent, ComboboxItem, ComboboxList } from '@/components/ui/combobox';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectValue } from '@/components/ui/select';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import CellButton from './cell-button.svelte';
    import CellTrigger from './cell-trigger.svelte';
    import { POPUP, useChoice } from './choice.svelte';
    import ReadOnlyChoice from './read-only-choice.svelte';
    import Swatch from './swatch.svelte';

    let {
        column,
        value,
        record,
        write,
    }: { column: SelectColumn; value: unknown; record: ResourceRecord; write?: CellWrite | null } = $props();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const cell = useCellWrite(() => write);
    const choice = useChoice(() => ({ column, value, record }));

    const items = $derived([
        ...(choice.clearable ? [{ value: '', label: choice.placeholder }] : []),
        ...(column.options ?? []),
    ]);
    const labels = $derived(Object.fromEntries(items.map((item) => [item.value, item.label])));
    // A value whose option is gone shows as it is.
    const label = $derived(labels[choice.chosen] ?? (choice.chosen || choice.placeholder));
    const isDisabled = (option: string) => column.disabledOptions?.includes(option) ?? false;

    function choose(next: string | null | undefined) {
        const key = next ?? '';
        if (key !== choice.chosen) cell.save(key === '' ? null : key);
    }

    // The search is the popup's, so it starts empty at each opening, and the focus goes back to the cell.
    let anchor = $state.raw<HTMLElement | null>(null);
    let query = $state('');
    function holdAnchor(element: HTMLElement) {
        anchor = element;
        return () => (anchor = null);
    }
    function clearQuery(open: boolean) {
        if (open) query = '';
    }
    function returnFocus(open: boolean) {
        if (!open) anchor?.focus();
    }
</script>

{#if cell.disabled}
    <ReadOnlyChoice {label} swatch={choice.swatch} />
{:else}
    <CellControl error={cell.error} fills>
        {#if column.searchableOptions === true}
            <Combobox
                bind:query
                {announcement}
                items={items.map((item) => item.value)}
                itemToLabel={(key: string) => labels[key] ?? key}
                bind:value={() => choice.chosen, choose}
                onOpenChange={clearQuery}
                onOpenChangeComplete={returnFocus}
            >
                <CellTrigger
                    label={column.label}
                    value={label}
                    swatch={choice.swatch}
                    invalid={!!cell.error}
                    {@attach holdAnchor}
                />
                <ComboboxContent {anchor} class={POPUP}>
                    <PopupSearch
                        label={t('table.filters.search', { label: column.label })}
                        placeholder={t('forms.fields.select.search')}
                    />
                    <ComboboxEmpty>{t('forms.fields.select.empty')}</ComboboxEmpty>
                    <ComboboxList>
                        {#snippet children(state)}
                            {#each state.items as string[] as key (key)}
                                <ComboboxItem value={key} label={labels[key]} disabled={isDisabled(key)}>
                                    <span class="truncate">{labels[key]}</span>
                                </ComboboxItem>
                            {/each}
                        {/snippet}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        {:else}
            <Select {items} bind:value={() => choice.chosen, choose}>
                <SelectTrigger aria-label={column.label} aria-invalid={!!cell.error}>
                    {#snippet render({ props, state, children })}
                        <CellButton {...props}>{@render children?.(state)}</CellButton>
                    {/snippet}
                    <SelectValue class="items-center gap-1.5">
                        <Swatch color={choice.swatch} />
                        <span class="truncate">{label}</span>
                    </SelectValue>
                    <ChevronDownIcon aria-hidden="true" />
                </SelectTrigger>
                <SelectContent class={POPUP}>
                    <SelectGroup>
                        {#each items as item (item.value)}
                            <SelectItem value={item.value} disabled={isDisabled(item.value)}>{item.label}</SelectItem>
                        {/each}
                    </SelectGroup>
                </SelectContent>
            </Select>
        {/if}
    </CellControl>
{/if}
