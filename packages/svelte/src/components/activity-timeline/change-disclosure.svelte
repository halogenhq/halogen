<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';

    let { label, children }: { label: string; children: Snippet } = $props();
</script>

<Collapsible>
    <CollapsibleTrigger>
        {#snippet render({ props })}
            <Button variant="link" size="sm" {...props} class="h-auto p-0">{label}</Button>
        {/snippet}
    </CollapsibleTrigger>
    <CollapsibleContent class="mt-1 grid gap-1">{@render children()}</CollapsibleContent>
</Collapsible>
