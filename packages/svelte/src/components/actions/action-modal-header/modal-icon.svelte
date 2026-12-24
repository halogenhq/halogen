<script lang="ts">
    import { colorClass, type Action } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import { cn } from '@/lib/cn';

    // Inline in the heading's first line, so it travels with the text whether the header centres it or not.
    let { action }: { action: Action } = $props();
    const color = $derived(action.modalIconColor ?? action.color);
</script>

{#if action.modalIcon}
    <Icon
        name={action.modalIcon}
        aria-hidden="true"
        class={cn('me-2 inline size-5 align-text-bottom', color ? colorClass(color, 'text') : 'text-muted-foreground')}
    />
{/if}
