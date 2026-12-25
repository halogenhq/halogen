<script lang="ts">
    import { cellState, type ResourceRecord, type SelectColumn } from '@halogenhq/core';
    import type { CellWrite } from '@halogenhq/core/table';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import { useRelatedSearch } from '@/components/fields/select-relationship';
    import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
    import PopupSearch from '@/components/patterns/popup-search.svelte';
    import { Combobox, ComboboxContent, ComboboxItem, ComboboxList } from '@/components/ui/combobox';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import CellTrigger from './cell-trigger.svelte';
    import { POPUP, useChoice } from './choice.svelte';
    import ReadOnlyChoice from './read-only-choice.svelte';

    // Loads the options as it opens, and searches them on the server. The chosen record shows by the label that its row
    // carries.
    let {
        column,
        value,
        record,
        write,
        optionsUrl,
    }: {
        column: SelectColumn;
        value: unknown;
        record: ResourceRecord;
        write?: CellWrite | null;
        optionsUrl?: string;
    } = $props();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const cell = useCellWrite(() => write);
    const choice = useChoice(() => ({ column, value, record }));

    const label = $derived(cellState(record, column.name)?.label);
    // Every record the cell has shown keeps its label, so a failed write's rollback, which restores the key alone, and a
    // search whose results leave the chosen record out still name it. A reload's label is the server's for the key that
    // the row then holds.
    let named: Record<string, string> = {};
    let served: string | undefined;
    let picks = $state.raw<{ value: string; label: string }>();
    const known = $derived.by(() => {
        if (label !== served && label !== undefined && choice.chosen !== '')
            named = { ...named, [choice.chosen]: label };
        served = label;
        if (picks) named = { ...named, [picks.value]: picks.label };
        return named;
    });

    const related = useRelatedSearch(
        () => ({ url: optionsUrl ?? '', preload: false, params: {} }),
        () =>
            choice.chosen === ''
                ? []
                : [{ value: choice.chosen, label: known[choice.chosen] ?? label ?? choice.chosen }],
    );
    let query = $state('');
    const keys = $derived([
        ...(query === '' && choice.clearable ? [''] : []),
        ...related.options.map((option) => option.value),
    ]);

    function labelFor(key: string) {
        if (key === '') return choice.placeholder;
        const option = related.options.find((candidate) => candidate.value === key)?.label;
        return key === choice.chosen ? (known[key] ?? label ?? option ?? key) : (option ?? known[key] ?? key);
    }

    function choose(next: string | null | undefined) {
        const key = next ?? '';
        const option = related.options.find((candidate) => candidate.value === key);
        if (option) picks = { value: option.value, label: option.label };
        if (key !== choice.chosen) cell.save(key === '' ? null : key);
    }

    // The search is the popup's, so it starts empty at each opening, and the server searches what it holds.
    let anchor = $state.raw<HTMLElement | null>(null);
    function holdAnchor(element: HTMLElement) {
        anchor = element;
        return () => (anchor = null);
    }
    function search(text: string, details: { reason: string; composing?: boolean }) {
        query = text;
        related.props.onQueryChange(text, details);
    }
    function changeOpen(open: boolean) {
        if (!open) return;
        related.open();
        if (query !== '') search('', { reason: 'input-change' });
    }
    function returnFocus(open: boolean) {
        if (!open) anchor?.focus();
    }

    const loading = $derived(related.props.status === 'loading');
    const message = $derived.by(() => {
        if (loading) return t('forms.fields.select.searching');
        return related.failed ? t('forms.fields.select.failed') : t('forms.fields.select.empty');
    });
</script>

{#if cell.disabled}
    <ReadOnlyChoice label={labelFor(choice.chosen)} swatch={choice.swatch} />
{:else}
    <CellControl error={cell.error} fills>
        <Combobox
            {...related.props}
            {announcement}
            items={keys}
            itemToLabel={labelFor}
            bind:value={() => choice.chosen, choose}
            {query}
            disabled={optionsUrl === undefined}
            onQueryChange={search}
            onOpenChange={changeOpen}
            onOpenChangeComplete={returnFocus}
        >
            <CellTrigger
                label={column.label}
                value={labelFor(choice.chosen)}
                swatch={choice.swatch}
                invalid={!!cell.error}
                {@attach holdAnchor}
            />
            <ComboboxContent {anchor} class={POPUP}>
                {#if column.searchableOptions === true}
                    <PopupSearch
                        label={t('table.filters.search', { label: column.label })}
                        placeholder={t('forms.fields.select.search')}
                    />
                {/if}
                <ComboboxEmpty>{message}</ComboboxEmpty>
                <ComboboxList>
                    {#snippet children(state)}
                        {#each state.items as string[] as key (key)}
                            <ComboboxItem value={key} label={labelFor(key)}>
                                <span class="truncate">{labelFor(key)}</span>
                            </ComboboxItem>
                        {/each}
                    {/snippet}
                </ComboboxList>
                {#if keys.length > 0 && (related.failed || (loading && related.options.length === 0))}
                    <ComboboxNote>{message}</ComboboxNote>
                {/if}
            </ComboboxContent>
        </Combobox>
    </CellControl>
{/if}
