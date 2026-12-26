<script lang="ts">
    import type { Snippet } from 'svelte';
    import { CardContent } from '@/components/ui/card';
    import { cn } from '@/lib/cn';
    import InCard from './in-card.svelte';

    // A card's body, which lays out what it holds by the card's own width. The cards inside it draw themselves.
    let { fills = false, children }: { fills?: boolean; children?: Snippet } = $props();
    // As high as a card that its row stretches, which centres an empty state.
    const filling = $derived(fills && 'flex flex-1 flex-col');
</script>

<CardContent class={cn('min-w-0', filling)}>
    <InCard value={false}><div class={cn('@container min-w-0', filling)}>{@render children?.()}</div></InCard>
</CardContent>
