<script lang="ts">
    import type { Conversation } from '@halogenhq/core';
    import { CONVERSATION_TITLE_LIMIT, createConversationList } from '@halogenhq/core/assistant';
    import { announce } from '@ui-sdk/core';
    import { onMount } from 'svelte';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import RenameDialog from '@/components/rename-dialog.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { useSession } from '@/lib/use-session.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';
    import ConversationRow from './conversation-row.svelte';

    let {
        conversationsUrl,
        current,
        onOpen,
        onDeleted,
    }: {
        conversationsUrl: string;
        current?: string;
        onOpen: (id: string) => void;
        onDeleted: () => void;
    } = $props();

    const t = useTranslator();
    const session = useSession(createConversationList, () => ({
        conversationsUrl,
        t,
        onFailure: (title: string) => void toast({ status: 'danger', title }),
    }));
    onMount(() => void session.load());
    const list = useSnapshot(session, (snapshot) => snapshot);
    const { conversations, loading, failed, hasMore } = $derived(list.current);

    let acting = $state.raw<Conversation>();
    let renaming = $state(false);
    let deleting = $state(false);
    function rename(conversation: Conversation) {
        acting = conversation;
        renaming = true;
    }
    function askToDelete(conversation: Conversation) {
        acting = conversation;
        deleting = true;
    }

    // The focus goes to the first conversation that Show more brings, back to a row's menu after its dialog, and to a
    // neighbour after a delete.
    let root = $state.raw<HTMLElement | null>(null);
    let added: number | null = null;
    const buttons = (index: number) => root?.querySelectorAll('[data-item]')[index]?.querySelectorAll('button');
    function afterDialog(deleted: boolean) {
        const index = conversations.findIndex(({ id }) => id === acting?.id);
        if (!deleted) return buttons(index)?.[1];
        return buttons(index + 1)?.[0] ?? buttons(index - 1)?.[0] ?? root;
    }
    $effect(() => {
        void conversations;
        if (added !== null) buttons(added)?.[0].focus();
        added = null;
    });
    async function loadMore() {
        added = conversations.length;
        await session.load();
        if (session.getSnapshot().failed) added = null;
    }
    async function remove(id: string) {
        if (!(await session.remove(id))) return;
        announce(t('assistant.history.deleted'));
        if (id === current) onDeleted();
    }
</script>

<div bind:this={root} class="flex flex-col gap-1 outline-none" tabindex="-1">
    {#if conversations.length > 0}
        <ul class="flex flex-col gap-0.5" aria-label={t('assistant.history.title')}>
            {#each conversations as conversation (conversation.id)}
                <ConversationRow
                    {conversation}
                    isCurrent={conversation.id === current}
                    onOpen={() => onOpen(conversation.id)}
                    onRename={() => rename(conversation)}
                    onDelete={() => askToDelete(conversation)}
                />
            {/each}
        </ul>
    {:else if loading}
        <div class="flex flex-col gap-3 p-2" role="status" aria-label={t('assistant.history.loading')}>
            {#each [0, 1, 2] as row (row)}
                <Skeleton class="h-9 w-full" aria-hidden="true" />
            {/each}
        </div>
    {:else if !failed && !hasMore}
        <EmptyState size="compact" titleAs="p" title={t('assistant.history.empty')} />
    {/if}
    {#if failed}
        <p class="px-2 py-1 text-destructive" role="alert">{t('assistant.history.failed')}</p>
    {/if}
    {#if failed || (hasMore && conversations.length > 0)}
        <Button variant="ghost" size="sm" aria-busy={loading || undefined} onclick={loadMore}>
            {t(failed ? 'assistant.try_again' : 'assistant.history.more')}
        </Button>
    {/if}
    {#if acting}
        {const { id, title } = $derived(acting)}
        {#if renaming}
            <RenameDialog
                {title}
                limit={CONVERSATION_TITLE_LIMIT}
                onRename={(title) => session.rename(id, title)}
                onClose={() => (renaming = false)}
                finalFocus={() => afterDialog(false)}
            />
        {/if}
        <ConfirmDialog
            bind:open={deleting}
            title={t('screens.delete.heading', { title })}
            description={t('table.delete.description')}
            submit={t('actions.delete')}
            danger
            finalFocus={afterDialog}
            onConfirm={() => void remove(id)}
        />
    {/if}
</div>
