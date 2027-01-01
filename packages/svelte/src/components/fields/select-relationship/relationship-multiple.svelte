<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import { optionOf } from '@halogenhq/core/choices';
    import { untrack } from 'svelte';
    import { Chips, Options, type ListProps } from '@/components/fields/select-parts';
    import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import CreateOption from './create-option.svelte';
    import RelatedModals from './related-modals.svelte';
    import TableButton from './table-button.svelte';
    import { useRelatedSearch, type Related } from './use-related-search.svelte';

    // The chips of the records that a many-to-many select links, over a combobox that searches them on the server.
    let { choice, value, labels, related, onChange, onBlur }: ListProps & { labels: SelectOption[]; related: Related } =
        $props();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    let modals = $state<ReturnType<typeof RelatedModals>>();

    // The chosen records keep their labels while the options show the results of another search.
    let known = $state.raw(untrack(() => labels));
    const search = useRelatedSearch(
        () => related,
        () => [],
    );
    const all = $derived([...known, ...search.options]);
    const label = (key: string) => optionOf(all, key).label;
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const creates = $derived(related.optionForm.create && (choice.maxItems === null || value.length < choice.maxItems));

    function choose(keys: string[]) {
        const added = search.options.filter(
            (option) => keys.includes(option.value) && !known.some((other) => other.value === option.value),
        );
        if (added.length > 0) known = [...known, ...added];
        onChange(keys);
    }

    function onSaved(option: SelectOption) {
        known = [...known.filter((other) => other.value !== option.value), option];
        if (!value.includes(option.value)) onChange([...value, option.value]);
    }

    function onChoose(chosen: SelectOption[]) {
        known = chosen;
        onChange(chosen.map((option) => option.value));
    }
</script>

{#snippet actions()}
    {#if related.table.show}
        <TableButton label={related.table.label} onclick={() => modals?.choose()} />
    {/if}
{/snippet}

<Combobox
    {...search.props}
    multiple
    {announcement}
    autoHighlight={creates}
    itemToLabel={label}
    maxSelected={choice.maxItems ?? undefined}
    name={choice.name}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (keys) => choose(keys ?? [])}
    onOpenChange={(open) => open && search.open()}
>
    <Chips {...anchor.props} {choice} {label} onReorder={onChange} {onBlur} {actions} />
    <Options
        {choice}
        options={search.options}
        {isDisabled}
        anchor={anchor.current}
        failed={search.failed}
        total={search.total}
    >
        {#if creates}<CreateOption onCreate={(query) => modals?.create(query)} />{/if}
    </Options>
</Combobox>
<RelatedModals
    bind:this={modals}
    {related}
    chosen={value.map((key) => optionOf(all, key))}
    multiple
    maxItems={choice.maxItems}
    disabledOptions={choice.disabledOptions}
    {onSaved}
    {onChoose}
/>
