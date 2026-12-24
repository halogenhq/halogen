<script lang="ts">
    import { MessageScroller as MessageScrollerPrimitive } from '@shadcn-svelte/primitives/message-scroller';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof MessageScrollerPrimitive.Content> = $props();
</script>

<MessageScrollerPrimitive.Content
    data-slot="message-scroller-content"
    class={cn('flex h-max min-h-full flex-col gap-6', className)}
    {...props}
/>
