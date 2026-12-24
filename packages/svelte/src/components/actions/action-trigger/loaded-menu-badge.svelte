<script lang="ts">
    import type { Action } from '@halogenhq/core';
    import { useActionBadge } from '@/lib/use-action-badge.svelte';
    import MenuBadge from './menu-badge.svelte';

    let { action }: { action: Action } = $props();
    const badge = useActionBadge(() => action);
</script>

{#if badge.current}<MenuBadge badge={badge.current} />{/if}
