<script module lang="ts">
    // From the container's `2xl` up, a half takes three of six tracks, and a third two from `4xl`.
    const WIDTHS = {
        full: 'col-span-full',
        half: 'col-span-full @2xl:col-span-3',
        third: 'col-span-full @2xl:col-span-3 @4xl:col-span-2',
    };
</script>

<script lang="ts">
    import type { ScreenView } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import ScreenPart from './screen-part.svelte';

    // A screen's parts in the order that it gives them, each with the data that its own URL answers. A part that names
    // something gone or closed to the viewer comes as a notice, in its place. An answer stacks them on its card, and a
    // table's rows are the card's own lines.
    let {
        view,
        place,
    }: {
        view: ScreenView;
        // On its own page, under the page's title, or in an answer, under the screen's title in a message.
        place: 'page' | 'answer';
    } = $props();
</script>

{#if place === 'answer'}
    <!-- A table's records start with a rule of their own. -->
    {#each view.parts as part, index (index)}
        <div
            class={cn(
                'min-w-0',
                (part.type !== 'table' || part.heading) && 'border-t',
                part.type !== 'table' && 'px-4 py-3',
            )}
        >
            <ScreenPart {part} {index} {place} />
        </div>
    {/each}
{:else}
    <div class="@container">
        <div class="grid grid-cols-1 gap-4 max-sm:gap-3 @2xl:grid-cols-6">
            {#each view.parts as part, index (index)}
                <div class={cn('min-w-0', WIDTHS[part.width ?? 'full'])}><ScreenPart {part} {index} {place} /></div>
            {/each}
        </div>
    </div>
{/if}
