<script lang="ts">
    import type { Snippet } from 'svelte';
    import { SectionBody } from '@/components/patterns/section';
    import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
    import { cn } from '@/lib/cn';

    // A widget's card. Every widget's title is on one line and of one size, so that the cards of a row start level.
    let {
        headingAs = 'h2',
        heading,
        description,
        children,
        tools,
    }: {
        heading?: string | null;
        headingAs?: 'h2' | 'h5';
        description?: string | null;
        children?: Snippet;
        // On a chart's title's line.
        tools?: Snippet;
    } = $props();
</script>

<Card class={cn('h-full', tools && '@container gap-3 py-3')} data-halogen-card="">
    {#if tools}
        <div class="flex min-h-7 flex-wrap items-center gap-x-4 gap-y-1 px-(--card-spacing)">
            {#if heading}
                <svelte:element this={headingAs} class="min-w-0 truncate text-sm font-medium">
                    {heading}
                </svelte:element>
            {/if}
            {@render tools()}
            {#if description}
                <p class="basis-full text-sm text-muted-foreground">{description}</p>
            {/if}
        </div>
    {:else if heading}
        <CardHeader>
            <CardTitle class="text-sm"><svelte:element this={headingAs}>{heading}</svelte:element></CardTitle>
            {#if description}
                <CardDescription>{description}</CardDescription>
            {/if}
        </CardHeader>
    {/if}
    <SectionBody fills>{@render children?.()}</SectionBody>
</Card>
