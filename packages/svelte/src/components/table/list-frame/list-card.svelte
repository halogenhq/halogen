<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { Card } from '@/components/ui/card';
    import { LIST_CARD } from './context';

    // It cuts its corners without a scroll of its own, which would hold what sticks to the window.
    let {
        isFlush,
        children,
    }: {
        // On a card that another part draws.
        isFlush?: boolean;
        children: Snippet;
    } = $props();
    setContext(LIST_CARD, true);
</script>

{#if isFlush}
    {@render children()}
{:else}
    <Card class="gap-0 overflow-clip py-0" data-halogen-card="">{@render children()}</Card>
{/if}
