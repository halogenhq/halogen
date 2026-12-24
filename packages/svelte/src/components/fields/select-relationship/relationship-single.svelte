<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import { untrack } from 'svelte';
    import {
        labelOf,
        Options,
        SearchInput,
        useSelectedLabel,
        type SingleProps,
    } from '@/components/fields/select-parts';
    import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import CreateOption from './create-option.svelte';
    import RelatedModals from './related-modals.svelte';
    import TableButton from './table-button.svelte';
    import { optionOf, useRelatedSearch, type Related } from './use-related-search.svelte';

    // A combobox over a related model's records, searched on the server as the user types. It starts with the chosen
    // record, labelled by the preloaded label, and loads the first records when it opens.
    let { choice, value, label, related, onChange, onBlur }: SingleProps & { label?: string; related: Related } =
        $props();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    let input = $state<HTMLInputElement | null>(null);
    let modals = $state<ReturnType<typeof RelatedModals>>();
    const selected = useSelectedLabel(() => input);

    // The chosen record keeps its label while the options show the results of another search.
    let known = $state.raw<SelectOption[]>(untrack(() => (value === null ? [] : [{ value, label: label ?? value }])));
    const search = useRelatedSearch(
        () => related,
        () => known,
    );
    const all = $derived([...known, ...search.options]);
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);

    function choose(key: string | null, option = search.options.find((option) => option.value === key)) {
        if (option) known = [option];
        onChange(key);
    }

    function onChoose(chosen: SelectOption[]) {
        known = chosen;
        onChange(chosen[0]?.value ?? null);
    }
</script>

{#snippet actions()}
    {#if value !== null && related.optionForm.edit}
        <InputGroupButton
            size="icon-xs"
            aria-label={t('forms.fields.select.edit_option', { label: related.optionForm.label })}
            onclick={() => modals?.edit(value)}
        >
            <PencilIcon />
        </InputGroupButton>
    {/if}
    {#if related.table.show}
        <TableButton label={related.table.label} onclick={() => modals?.choose()} />
    {/if}
{/snippet}

<Combobox
    {...search.props}
    {announcement}
    autoHighlight={related.optionForm.create}
    itemToLabel={(key: string) => labelOf(all, key)}
    name={choice.name}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (key) => choose(key ?? null)}
    onOpenChange={(open, details) => {
        if (open) search.open();
        selected.onOpenChange(open, details);
    }}
    onOpenChangeComplete={selected.onOpenChangeComplete}
>
    <SearchInput {...anchor.props} bind:input {choice} {onBlur} {actions} />
    <Options
        {choice}
        options={search.options}
        {isDisabled}
        anchor={anchor.current}
        failed={search.failed}
        total={search.total}
    >
        {#if related.optionForm.create}<CreateOption onCreate={(query) => modals?.create(query)} />{/if}
    </Options>
</Combobox>
<RelatedModals
    bind:this={modals}
    {related}
    chosen={value === null ? [] : [optionOf(all, value)]}
    multiple={false}
    maxItems={null}
    disabledOptions={choice.disabledOptions}
    onSaved={(option) => choose(option.value, option)}
    {onChoose}
/>
