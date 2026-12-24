<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';

    let { option }: { option: SelectOption } = $props();
</script>

{#if !option.image && !option.icon && !option.description}
    {option.label}
{:else}
    <span class="flex min-w-0 items-center gap-2">
        {#if option.image}
            <img src={option.image} alt="" class="size-6 shrink-0 rounded-full object-cover" />
        {/if}
        {#if option.icon}<Icon name={option.icon} aria-hidden="true" class="size-4 shrink-0" />{/if}
        <span class="flex min-w-0 flex-col">
            <span>{option.label}</span>
            {#if option.description}<span class="text-xs text-muted-foreground">{option.description}</span>{/if}
        </span>
    </span>
{/if}
