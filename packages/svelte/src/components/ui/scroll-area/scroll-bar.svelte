<script lang="ts">
    import {
        ScrollAreaScrollbar as ScrollAreaScrollbarPrimitive,
        ScrollAreaThumb as ScrollAreaThumbPrimitive,
    } from '@ui-sdk/svelte/scroll-area';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        orientation = 'vertical',
        ...props
    }: ComponentProps<typeof ScrollAreaScrollbarPrimitive> = $props();
</script>

<ScrollAreaScrollbarPrimitive
    {orientation}
    class={cn(
        'flex touch-none p-px transition-colors select-none data-horizontal:h-2.5 data-horizontal:flex-col data-horizontal:border-t data-horizontal:border-t-transparent data-vertical:h-full data-vertical:w-2.5 data-vertical:border-s data-vertical:border-s-transparent',
        className,
    )}
    {...props}
>
    <ScrollAreaThumbPrimitive class="relative flex-1 rounded-full bg-border" />
</ScrollAreaScrollbarPrimitive>
