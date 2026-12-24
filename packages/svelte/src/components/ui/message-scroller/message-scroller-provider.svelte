<script lang="ts">
    import { MessageScroller as MessageScrollerPrimitive } from '@shadcn-svelte/primitives/message-scroller';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof MessageScrollerPrimitive.Provider> = $props();
</script>

<MessageScrollerPrimitive.Provider {...props} />
