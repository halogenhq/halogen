<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

    // The card of an overview's figures, which fill it to its edges under its heading.
    let {
        headingAs = 'h2',
        heading,
        description,
        children,
    }: { heading?: string | null; headingAs?: 'h2' | 'h5'; description?: string | null; children: Snippet } = $props();
</script>

<Card class="gap-0 overflow-clip py-0" data-halogen-card="">
    {#if heading}
        <CardHeader class="py-4">
            <CardTitle class="text-sm"><svelte:element this={headingAs}>{heading}</svelte:element></CardTitle>
            {#if description}
                <CardDescription>{description}</CardDescription>
            {/if}
        </CardHeader>
    {/if}
    {@render children()}
</Card>
