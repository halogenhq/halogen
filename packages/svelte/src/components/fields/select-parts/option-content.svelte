<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';

    let {
        option,
        isPictured,
    }: {
        option: SelectOption;
        // Whether an option of the list has a picture, whose place the others keep empty.
        isPictured: boolean;
    } = $props();
</script>

{#if !isPictured && !option.icon && !option.description}
    {option.label}
{:else}
    <span class="flex min-w-0 items-center gap-2">
        {#if option.image}
            <img src={option.image} alt="" class="size-6 shrink-0 rounded-full object-cover" />
        {:else if isPictured}
            <span class="size-6 shrink-0"></span>
        {/if}
        {#if option.icon}<Icon name={option.icon} aria-hidden="true" class="size-4 shrink-0" />{/if}
        <span class="flex min-w-0 flex-col">
            <span>{option.label}</span>
            {#if option.description}<span class="text-xs text-muted-foreground">{option.description}</span>{/if}
        </span>
    </span>
{/if}
