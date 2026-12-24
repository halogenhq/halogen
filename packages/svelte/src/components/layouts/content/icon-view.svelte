<script lang="ts">
    import type { IconPrime } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import { NameTip } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';
    import { textColor } from './text-color';

    // Screen readers name it by its label, and pass over one without.
    let { component }: { component: IconPrime } = $props();
</script>

{#snippet drawn()}
    <Icon name={component.icon} aria-hidden="true" class={cn('size-5', textColor(component.color))} />
{/snippet}

{#if component.label}
    <NameTip name={component.label}>
        {#snippet render({ props })}
            <span {...props} role="img" class="inline-flex">{@render drawn()}</span>
        {/snippet}
    </NameTip>
{:else}
    {@render drawn()}
{/if}
