<script lang="ts">
    import { MessageScroller as MessageScrollerPrimitive } from '@shadcn-svelte/primitives/message-scroller';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof MessageScrollerPrimitive.Root> = $props();
</script>

<MessageScrollerPrimitive.Root
    data-slot="message-scroller"
    class={cn('group/message-scroller relative flex size-full min-h-0 flex-col overflow-hidden', className)}
    {...props}
/>
