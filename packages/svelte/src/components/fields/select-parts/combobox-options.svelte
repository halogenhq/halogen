<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import type { SelectChoice } from '@halogenhq/core/choices';
    import type { Snippet } from 'svelte';
    import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
    import {
        ComboboxContent,
        ComboboxGroup,
        ComboboxItem,
        ComboboxLabel,
        ComboboxList,
        ComboboxSeparator,
    } from '@/components/ui/combobox';
    import { useTranslator } from '@/lib/i18n';
    import OptionContent from './option-content.svelte';

    // A combobox's list, which the combobox filters as the user types or a relationship's search has filtered, says why
    // it shows no option, and under it how many of the server's records show, as the next page loads on scrolling.
    // `children` end the list, with the option that creates a record from what the user typed.
    let {
        choice,
        options,
        isDisabled,
        anchor,
        failed = false,
        total,
        children: last,
    }: {
        choice: SelectChoice;
        options: SelectOption[];
        isDisabled: (key: string) => boolean;
        anchor: HTMLElement | null;
        failed?: boolean;
        // How many records the server's search finds, when it sends them a page at a time.
        total?: number;
        children?: Snippet;
    } = $props();
    const t = useTranslator();
    const groups = $derived(choice.groups ?? [{ label: '', items: options }]);
    const isPictured = $derived(options.some(({ image }) => image));
</script>

{#snippet items(options: SelectOption[])}
    {#each options as option (option.value)}
        <ComboboxItem value={option.value} label={option.label} disabled={isDisabled(option.value)}>
            <OptionContent {option} {isPictured} />
        </ComboboxItem>
    {/each}
{/snippet}

<ComboboxContent {anchor} side={choice.side}>
    <ComboboxEmpty>
        {#snippet children(state)}
            {state.loading ? choice.messages.loading : failed ? choice.messages.failed : choice.messages.empty}
        {/snippet}
    </ComboboxEmpty>
    <ComboboxList>
        {#each groups as group, index (group.label || index)}
            {#if group.label === ''}
                {#if index > 0}<ComboboxSeparator />{/if}
                {@render items(group.items)}
            {:else}
                <ComboboxGroup>
                    <ComboboxLabel>{group.label}</ComboboxLabel>
                    {@render items(group.items)}
                </ComboboxGroup>
            {/if}
        {/each}
        {@render last?.()}
    </ComboboxList>
    {#if failed && options.length > 0}<ComboboxNote>{choice.messages.failed}</ComboboxNote>{/if}
    {#if !failed && total !== undefined && total > options.length}
        <ComboboxNote>
            {#snippet children(state)}
                {state.loading ? '' : t('forms.fields.select.showing', { count: state.count, total })}
            {/snippet}
        </ComboboxNote>
    {/if}
</ComboboxContent>
