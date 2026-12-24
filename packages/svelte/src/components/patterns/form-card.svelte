<script lang="ts">
    import type { Snippet } from 'svelte';
    import { InCard } from '@/components/patterns/section';
    import { Card, CardContent, CardFooter } from '@/components/ui/card';

    // The card of a form that shares its page with others, with the form's own buttons in its footer. Its sections draw
    // no card of their own.
    let { footer, children }: { footer: Snippet; children: Snippet } = $props();
</script>

<Card data-halogen-card="" class="overflow-visible">
    <CardContent class="min-w-0"><InCard value {children} /></CardContent>
    <CardFooter class="flex-wrap gap-2">{@render footer()}</CardFooter>
</Card>
