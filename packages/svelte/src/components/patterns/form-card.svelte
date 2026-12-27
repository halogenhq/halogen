<script lang="ts">
    import type { Snippet } from 'svelte';
    import { InCard } from '@/components/patterns/section';
    import { Card, CardContent, CardFooter } from '@/components/ui/card';

    // The card that holds a whole form, with the form's own buttons in its footer. Its sections draw no card of their own.
    let {
        footer,
        titlesBeside = false,
        children,
    }: {
        footer?: Snippet;
        // Sets the sections' titles on the page, beside the card once the form is wide enough for both and in it before.
        titlesBeside?: boolean;
        children: Snippet;
    } = $props();
</script>

{#if titlesBeside}
    <!-- A title is as high as its section's row, so the card lies under the rows, in their second column. -->
    <div
        class="relative grid grid-cols-1 gap-x-6 text-sm [--card-spacing:--spacing(4)] @3xl/field-group:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]"
    >
        <Card data-halogen-card="" class="absolute inset-0 @3xl/field-group:col-start-2" />
        <CardContent class="relative col-span-full min-w-0 py-(--card-spacing) @3xl/field-group:px-0">
            <InCard value="beside" {children} />
        </CardContent>
        {#if footer}
            <CardFooter class="relative flex-wrap gap-2 @3xl/field-group:col-start-2">{@render footer()}</CardFooter>
        {/if}
    </div>
{:else}
    <Card data-halogen-card="" class="overflow-visible">
        <CardContent class="min-w-0"><InCard value {children} /></CardContent>
        {#if footer}<CardFooter class="flex-wrap gap-2">{@render footer()}</CardFooter>{/if}
    </Card>
{/if}
