<script lang="ts">
    import { MessageScroller as MessageScrollerPrimitive } from '@shadcn-svelte/primitives/message-scroller';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        scrollAnchor = false,
        ...props
    }: ComponentProps<typeof MessageScrollerPrimitive.Item> = $props();
</script>

<MessageScrollerPrimitive.Item
    data-slot="message-scroller-item"
    {scrollAnchor}
    class={cn('min-w-0 shrink-0 [contain-intrinsic-size:auto_10rem] [content-visibility:auto]', className)}
    {...props}
/>
