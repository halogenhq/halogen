<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import type { SelectChoice } from '@halogenhq/core/choices';
    import { SelectGroup, SelectItem, SelectLabel, SelectSeparator } from '@/components/ui/select';
    import OptionContent from './option-content.svelte';

    let { choice, isDisabled }: { choice: SelectChoice; isDisabled: (key: string) => boolean } = $props();
    const groups = $derived(choice.groups ?? [{ label: '', items: choice.options }]);
    const isPictured = $derived(choice.options.some(({ image }) => image));
</script>

{#snippet items(options: SelectOption[])}
    {#each options as option (option.value)}
        <SelectItem value={option.value} disabled={isDisabled(option.value)}>
            <OptionContent {option} {isPictured} />
        </SelectItem>
    {/each}
{/snippet}

{#if choice.options.length === 0}
    <SelectItem value="" disabled>{choice.messages.empty}</SelectItem>
{:else}
    {#each groups as group, index (group.label || index)}
        {#if group.label === ''}
            {#if index > 0}<SelectSeparator />{/if}
            {@render items(group.items)}
        {:else}
            <SelectGroup class="p-0 not-first:mt-1.5">
                <SelectLabel>{group.label}</SelectLabel>
                {@render items(group.items)}
            </SelectGroup>
        {/if}
    {/each}
{/if}
