<script lang="ts">
    import type { DiscussionMessage } from '@halogenhq/core';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // A message's actions, those that the server says the reader may take. A delete asks first, in their place.
    let {
        message,
        canReply,
        onReply,
        onEdit,
        onDelete,
    }: {
        message: DiscussionMessage;
        canReply: boolean;
        onReply?: () => void;
        onEdit?: () => void;
        onDelete?: () => void;
    } = $props();

    const t = useTranslator();
    let confirming = $state(false);
</script>

<div class="-ms-2 mt-1 flex flex-wrap gap-1">
    {#if confirming}
        <span class="self-center text-xs text-muted-foreground">{t('discussions.delete_confirm')}</span>
        <Button variant="destructive" size="xs" onclick={onDelete}>{t('discussions.delete')}</Button>
        <Button variant="ghost" size="xs" onclick={() => (confirming = false)}>
            {t('discussions.composer.cancel')}
        </Button>
    {:else}
        {#if canReply}
            <Button variant="ghost" size="xs" onclick={onReply}>{t('discussions.reply')}</Button>
        {/if}
        {#if message.canEdit}
            <Button variant="ghost" size="xs" onclick={onEdit}>{t('discussions.edit')}</Button>
        {/if}
        {#if message.canDelete}
            <Button variant="ghost" size="xs" onclick={() => (confirming = true)}>{t('discussions.delete')}</Button>
        {/if}
    {/if}
</div>
