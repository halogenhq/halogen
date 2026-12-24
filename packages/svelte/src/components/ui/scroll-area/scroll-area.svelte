<script lang="ts">
    import {
        ScrollArea as ScrollAreaPrimitive,
        ScrollAreaViewport as ScrollAreaViewportPrimitive,
        ScrollAreaCorner as ScrollAreaCornerPrimitive,
    } from '@ui-sdk/svelte/scroll-area';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import ScrollBar from './scroll-bar.svelte';

    let { class: className, children: content, ...props }: ComponentProps<typeof ScrollAreaPrimitive> = $props();
</script>

<ScrollAreaPrimitive class={cn('relative', className)} {...props}>
    {#snippet children(state)}
        <ScrollAreaViewportPrimitive
            class="size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1"
        >
            {@render content?.(state)}
        </ScrollAreaViewportPrimitive>
        <ScrollBar />
        <ScrollAreaCornerPrimitive />
    {/snippet}
</ScrollAreaPrimitive>
