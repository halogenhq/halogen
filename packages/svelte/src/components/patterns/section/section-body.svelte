<script lang="ts">
    import type { Snippet } from 'svelte';
    import { CardContent } from '@/components/ui/card';
    import InCard from './in-card.svelte';

    // A card's body, which lays out what it holds by the card's own width. The cards inside it draw themselves.
    let { children }: { children?: Snippet } = $props();
</script>

<CardContent class="min-w-0">
    <InCard value={false}><div class="@container min-w-0">{@render children?.()}</div></InCard>
</CardContent>
