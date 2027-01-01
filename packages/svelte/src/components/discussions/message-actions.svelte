<script lang="ts">
    import type { DiscussionMessage } from '@halogenhq/core';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import ConfirmDelete from './confirm-delete.svelte';

    // A message's actions, those that the server says the reader may take. A delete asks first, in their place.
    let {
        message,
        canReply,
        isMuted,
        onReply,
        onEdit,
        onDelete,
        onMute,
    }: {
        message: DiscussionMessage;
        canReply: boolean;
        // Whether the reader muted the thread that the message starts, where its replies notify them.
        isMuted?: boolean;
        onReply?: () => void;
        onEdit?: () => void;
        onDelete?: () => void;
        onMute?: () => void;
    } = $props();

    const t = useTranslator();
    let confirming = $state(false);
</script>

<div class="-ms-2 mt-1 flex flex-wrap gap-1">
    {#if confirming}
        <ConfirmDelete id={message.id} {onDelete} onCancel={() => (confirming = false)} />
    {:else}
        {#if canReply}
            <Button variant="ghost" size="xs" data-message-action="reply" onclick={onReply}>
                {t('discussions.reply')}
            </Button>
        {/if}
        {#if message.canEdit}
            <Button variant="ghost" size="xs" data-message-action="edit" onclick={onEdit}>
                {t('discussions.edit')}
            </Button>
        {/if}
        {#if isMuted !== undefined}
            <Button variant="ghost" size="xs" data-message-action="mute" onclick={onMute}>
                {t(isMuted ? 'discussions.unmute' : 'discussions.mute')}
            </Button>
        {/if}
        {#if message.canDelete}
            <Button variant="ghost" size="xs" data-message-action="delete" onclick={() => (confirming = true)}>
                {t('discussions.delete')}
            </Button>
        {/if}
    {/if}
</div>
