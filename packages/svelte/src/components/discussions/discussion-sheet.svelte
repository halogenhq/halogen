<script lang="ts">
    import type { Discussion, DiscussionMessage as Message, DiscussionUser } from '@halogenhq/core';
    import {
        deleteMessage,
        discussionDraftKey,
        editMessage,
        fetchLoaded,
        fetchThread,
        mergeMessages,
        postMessage,
        threads,
        writeLastSeen,
    } from '@halogenhq/core/discussions';
    import MessageCircleIcon from '@lucide/svelte/icons/message-circle';
    import { announce } from '@ui-sdk/core';
    import { untrack } from 'svelte';
    import DiscussionComposer from '@/components/discussions/discussion-composer.svelte';
    import MessageView from '@/components/discussions/discussion-message.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePolling } from '@/lib/use-polling.svelte';
    import { useRememberedDraft } from '@/lib/use-remembered-draft.svelte';

    // In the side panel, beside the page, so that the user keeps editing while it is open.
    let { discussion, seenKey }: { discussion: Discussion; seenKey: string } = $props();

    const t = useTranslator();
    let messages = $state.raw<Message[]>([]);
    let before = $state<string | null>(null);
    let loaded = $state(false);
    let status = $state('');
    const draft = useRememberedDraft(untrack(() => discussionDraftKey(discussion.url)));
    let replyTo = $state<string | null>(null);
    let reply = $state('');
    let editing = $state.raw<{ id: string; body: string } | null>(null);
    const known = new Set<string>();
    const drawn = $derived(threads(messages));

    function remember(incoming: Message[], announceNew: boolean) {
        const fresh = incoming.filter((message) => !known.has(message.id));
        for (const message of incoming) known.add(message.id);
        messages = mergeMessages(messages, incoming);
        writeLastSeen(seenKey, incoming.at(-1)?.id);
        const others = fresh.filter((message) => !message.isOwn && !message.deleted);
        if (!announceNew || others.length === 0) return;
        announce(
            others.length === 1
                ? t('discussions.new_message', { name: others[0].author?.name ?? t('discussions.former_user') })
                : t('discussions.new_messages', { count: others.length }),
        );
    }

    // The newest messages as the sheet opens, and as the page's `discussion` prop reloads, every message shown again back
    // to the oldest, so that an edit or a delete of one that an older page brought shows too. The prop's identity changes
    // with each reload, live or polled.
    $effect(() => {
        const { url } = discussion;
        const controller = new AbortController();
        untrack(() => fetchLoaded(url, messages[0]?.id ?? null, controller.signal)).then(
            (thread) => {
                remember(thread.messages, loaded);
                before = thread.before ?? null;
                loaded = true;
            },
            () => {},
        );
        return () => controller.abort();
    });

    const interval = untrack(() => discussion.pollingInterval ?? 0) * 1000;
    usePolling(
        interval,
        () => ({ only: ['discussion'] }),
        () => interval > 0,
    );

    async function older() {
        if (!before) return;
        const thread = await fetchThread(discussion.url, { before });
        remember(thread.messages, false);
        before = thread.before ?? null;
    }

    function unnotified(keys: Array<number | string>, picked: DiscussionUser[]) {
        if (keys.length === 0) return;
        const names = keys.map((key) => picked.find((user) => user.id === key)?.name ?? String(key));
        status = t('discussions.unnotified', { count: names.length, names: names.join(', ') });
    }

    const send =
        (parentId: string | null) =>
        async (body: string, mentions: Array<number | string>, picked: DiscussionUser[]): Promise<boolean> => {
            status = '';
            try {
                const posted = await postMessage(discussion.url, { body, parentId, mentions });
                remember([posted.message], false);
                unnotified(posted.unnotified, picked);
                if (parentId) {
                    reply = '';
                    replyTo = null;
                } else {
                    draft.current = '';
                }
                return true;
            } catch {
                status = t('discussions.failed');
                return false;
            }
        };

    const save =
        (id: string) =>
        async (body: string, mentions: Array<number | string>, picked: DiscussionUser[]): Promise<boolean> => {
            status = '';
            try {
                const posted = await editMessage(discussion.url, id, { body, mentions });
                remember([posted.message], false);
                unnotified(posted.unnotified, picked);
                editing = null;
                return true;
            } catch {
                status = t('discussions.failed');
                return false;
            }
        };

    async function remove(message: Message) {
        await deleteMessage(discussion.url, message.id);
        remember(
            [{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }],
            false,
        );
    }
</script>

{#snippet item(message: Message, isReply: boolean)}
    <MessageView
        {message}
        hasActions
        canReply={!isReply && discussion.canPost}
        onReply={() => (replyTo = message.id)}
        onEdit={() => (editing = { id: message.id, body: message.body ?? '' })}
        onDelete={() => void remove(message)}
        editor={editing?.id === message.id ? editor : undefined}
    />
    {#snippet editor()}
        <DiscussionComposer
            bind:value={() => editing?.body ?? '', (body) => (editing = { id: message.id, body })}
            url={discussion.url}
            send={save(message.id)}
            canCancel
            onCancel={() => (editing = null)}
            label={t('discussions.composer.label')}
            placeholder={t('discussions.composer.placeholder')}
            submitLabel={t('discussions.composer.save')}
            autofocus
        />
    {/snippet}
{/snippet}

<div class="flex-1 overflow-y-auto p-4">
    {#if before}
        <Button class="mb-4 w-full" variant="outline" size="sm" onclick={() => void older()}>
            {t('discussions.load_older')}
        </Button>
    {/if}
    {#if loaded && messages.length === 0}
        <EmptyState
            size="compact"
            titleAs="p"
            title={t('discussions.empty')}
            description={t('discussions.empty_description')}
        >
            {#snippet icon()}
                <MessageCircleIcon />
            {/snippet}
        </EmptyState>
    {:else}
        <ol class="flex flex-col gap-5">
            {#each drawn as { message, replies } (message.id)}
                <li>
                    {@render item(message, Boolean(message.parentId))}
                    {#if replies.length > 0 || replyTo === message.id}
                        <ol
                            class="mt-5 ms-11 flex flex-col gap-5"
                            aria-label={t('discussions.replies', { count: replies.length })}
                        >
                            {#each replies as each (each.id)}
                                <li>
                                    {@render item(each, true)}
                                </li>
                            {/each}
                            {#if replyTo === message.id}
                                <li>
                                    <DiscussionComposer
                                        bind:value={reply}
                                        url={discussion.url}
                                        send={send(message.id)}
                                        canCancel
                                        label={t('discussions.composer.replying_to', {
                                            name: message.author?.name ?? t('discussions.former_user'),
                                        })}
                                        placeholder={t('discussions.composer.reply_placeholder')}
                                        submitLabel={t('discussions.reply')}
                                        autofocus
                                        onCancel={() => (replyTo = null)}
                                    />
                                </li>
                            {/if}
                        </ol>
                    {/if}
                </li>
            {/each}
        </ol>
    {/if}
</div>
<div class="border-t p-4">
    <p class="mb-2 text-xs text-muted-foreground empty:hidden" role="status">{status}</p>
    {#if discussion.canPost}
        <DiscussionComposer
            bind:value={draft.current}
            url={discussion.url}
            send={send(null)}
            label={t('discussions.composer.label')}
            placeholder={t('discussions.composer.placeholder')}
            submitLabel={t('discussions.composer.send')}
            autofocus
        />
    {:else}
        <p class="text-muted-foreground">{t('discussions.composer.read_only')}</p>
    {/if}
</div>
