<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import {
        MessageScroller,
        MessageScrollerButton,
        MessageScrollerContent,
        MessageScrollerItem,
        MessageScrollerProvider,
        MessageScrollerViewport,
    } from '@/components/ui/message-scroller';

    let { ids, ...props }: ComponentProps<typeof MessageScrollerProvider> & { ids: number[] } = $props();
</script>

<MessageScrollerProvider {...props}>
    <MessageScroller>
        <MessageScrollerViewport>
            <MessageScrollerContent>
                {#each ids as id (id)}
                    <MessageScrollerItem messageId={String(id)}>Message {id}</MessageScrollerItem>
                {/each}
            </MessageScrollerContent>
        </MessageScrollerViewport>
        <MessageScrollerButton />
    </MessageScroller>
</MessageScrollerProvider>
