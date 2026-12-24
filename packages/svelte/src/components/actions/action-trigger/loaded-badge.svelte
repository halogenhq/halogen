<script lang="ts">
    import type { Action } from '@halogenhq/core';
    import { useActionBadge } from '@/lib/use-action-badge.svelte';
    import CountBadge from './count-badge.svelte';

    // A badge that loads after the page has the room of two digits from the start, so the trigger keeps its width as it
    // comes.
    let { action, inline }: { action: Action; inline: boolean } = $props();
    const badge = useActionBadge(() => action);
</script>

{#if badge.current}
    <CountBadge badge={badge.current} {inline} class={inline ? 'min-w-6' : undefined} />
{:else if badge.current === undefined && inline}
    <span aria-hidden="true" class="h-4 w-6"></span>
{/if}
