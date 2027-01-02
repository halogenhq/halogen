<script lang="ts">
    import {
        errorMessage,
        type Discussion,
        type DiscussionAssistant,
        type DiscussionMessage as Message,
        type DiscussionUser,
        type Resource,
    } from '@halogenhq/core';
    import { contextOffers, shareContext, subscribeToContextOffers } from '@halogenhq/core/assistant-context';
    import {
        answerNews,
        answerToShow,
        askAgain,
        bringIntoView,
        deleteMessage,
        discussionDraftKey,
        editMessage,
        fetchLoaded,
        fetchThread,
        focusMessage,
        isInView,
        isUnfinished,
        mergeMessages,
        muteOf,
        muteThread,
        newestSeen,
        postMessage,
        reloadMessages,
        threads,
        writeLastSeen,
    } from '@halogenhq/core/discussions';
    import { usePage } from '@inertiajs/svelte';
    import MessageCircleIcon from '@lucide/svelte/icons/message-circle';
    import { announce } from '@ui-sdk/core';
    import { tick, untrack } from 'svelte';
    import { askInAssistant } from '@/components/assistant/assistant-button';
    import DiscussionComposer from '@/components/discussions/discussion-composer.svelte';
    import MessageView from '@/components/discussions/discussion-message.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { toast } from '@/lib/toast';
    import { useIsLive, usePolling } from '@/lib/use-polling.svelte';
    import { useRememberedDraft } from '@/lib/use-remembered-draft.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    const NEWS = {
        running: 'discussions.assistant.running',
        completed: 'assistant.answered',
        failed: 'discussions.assistant.failed',
    } as const;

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
    let assistant = $state.raw<DiscussionAssistant>();
    // Why the server took no question, under the message that it answers or under none.
    let refusal = $state.raw<{ parentId: string | null; reason: string }>();
    const page = usePage<{ resource?: Resource }>();
    const panel = usePanel();
    const record = useSnapshot({ subscribe: subscribeToContextOffers, getSnapshot: contextOffers }, (offers) =>
        offers.find((offer) => offer.type === 'record'),
    );
    const known = new Set<string>();
    const drawn = $derived(threads(messages));
    let list: HTMLElement;
    let hasAsked = false;

    async function show(id: string) {
        await tick();
        bringIntoView(list, id);
    }

    function remember(incoming: Message[], announceNew: boolean) {
        const fresh = incoming.filter((message) => !known.has(message.id));
        for (const message of incoming) known.add(message.id);
        messages = mergeMessages(messages, incoming);
        writeLastSeen(seenKey, newestSeen(incoming));
        const others = fresh.filter((message) => !message.isOwn && !message.deleted && !message.answer);
        if (!announceNew || others.length === 0) return;
        announce(
            others.length === 1
                ? t('discussions.new_message', { name: others[0].author?.name ?? t('discussions.former_user') })
                : t('discussions.new_messages', { count: others.length }),
        );
    }

    // The newest messages as the sheet opens, and as the page's `discussion` prop reloads, every message shown again back
    // to the oldest, so that an edit or a delete of one that an older page brought shows too. The prop's identity changes
    // with each reload, live or polled. The live event of a write leaves out who made it.
    let writes = $state(0);
    $effect(() => {
        void writes;
        const { url } = discussion;
        const controller = new AbortController();
        untrack(() => fetchLoaded(url, messages[0]?.id ?? null, controller.signal)).then(
            (thread) => {
                const news = loaded ? answerNews(messages, thread.messages) : undefined;
                const answer = answerToShow(messages, thread.messages, hasAsked, (id) => isInView(list, id));
                hasAsked = false;
                messages = reloadMessages(messages, thread.messages);
                remember(thread.messages, loaded);
                assistant = thread.assistant;
                if (news) announce(t(NEWS[news]));
                before = thread.before ?? null;
                loaded = true;
                if (answer) void show(answer);
            },
            () => {},
        );
        return () => controller.abort();
    });

    const interval = untrack(() => discussion.pollingInterval ?? 0) * 1000;
    const live = useIsLive(() => ['discussion']);
    usePolling(
        interval,
        () => ({ only: ['discussion'] }),
        () => interval > 0 && !live.current,
    );

    async function older() {
        if (!before) return;
        const thread = await fetchThread(discussion.url, { before });
        remember(thread.messages, false);
        before = thread.before ?? null;
        if (thread.before || !thread.messages[0]) return;
        await tick();
        focusMessage(thread.messages[0].id);
    }

    function unnotified(keys: Array<number | string>, picked: DiscussionUser[]) {
        if (keys.length === 0) return;
        const names = keys.map((key) => picked.find((user) => user.id === key)?.name ?? String(key));
        status = t('discussions.unnotified', { count: names.length, names: names.join(', ') });
    }

    const send =
        (parentId: string | null) =>
        async (
            body: string,
            mentions: Array<number | string>,
            picked: DiscussionUser[],
            asksAssistant: boolean,
        ): Promise<boolean> => {
            status = '';
            refusal = undefined;
            try {
                const posted = await postMessage(discussion.url, {
                    body,
                    parentId,
                    mentions,
                    ...(asksAssistant && { asksAssistant }),
                });
                remember([posted.message], false);
                announce(t('discussions.sent'));
                unnotified(posted.unnotified, picked);
                if (parentId) {
                    reply = '';
                    replyTo = null;
                    await tick();
                    focusMessage(posted.message.id);
                } else {
                    draft.current = '';
                }
                void show(posted.message.id);
                if (asksAssistant) {
                    hasAsked = true;
                    writes += 1;
                }
                return true;
            } catch (failure) {
                const reason = asksAssistant && errorMessage(failure);
                if (reason) refusal = { parentId, reason };
                else status = t('discussions.failed');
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
                announce(t('discussions.saved'));
                unnotified(posted.unnotified, picked);
                await closeEditor();
                return true;
            } catch {
                status = t('discussions.failed');
                return false;
            }
        };

    async function closeEditor() {
        const id = editing?.id;
        editing = null;
        await tick();
        if (id) focusMessage(id, 'edit');
    }
    async function closeReply(id: string) {
        replyTo = null;
        await tick();
        focusMessage(id, 'reply');
    }

    // The control that the user pressed goes with the answer that it was on.
    let composer: HTMLElement;
    const focusComposer = () => composer.querySelector('textarea')?.focus();

    async function tryAgain(message: Message) {
        status = '';
        try {
            await askAgain(discussion.url, message.id);
            focusComposer();
            hasAsked = true;
            writes += 1;
        } catch (failure) {
            status = errorMessage(failure) ?? t('discussions.failed');
        }
    }

    async function remove(message: Message) {
        await deleteMessage(discussion.url, message.id);
        if (isUnfinished(message)) {
            focusComposer();
            messages = messages.filter((each) => each.id !== message.id);
            writes += 1;
            return;
        }
        remember(
            [{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }],
            false,
        );
        await tick();
        focusMessage(message.id);
        announce(t('discussions.deleted'));
    }

    async function mute(message: Message) {
        status = '';
        const isMuted = !message.isMuted;
        try {
            await muteThread(discussion.url, message.id, isMuted);
            remember([{ ...message, isMuted }], false);
            void toast({
                status: 'success',
                title: t(isMuted ? 'discussions.muted' : 'discussions.unmuted'),
                body: isMuted ? t('discussions.muted.body') : undefined,
            });
        } catch (failure) {
            status = errorMessage(failure) ?? t('network.write_failed');
        }
    }

    const asking = $derived.by(() => {
        const offer = panel.current.assistant && record.current;
        return (
            assistant && {
                ...assistant,
                label: page.props.resource?.modelLabel ?? '',
                onAskPrivately: offer
                    ? (question: string) => {
                          shareContext(offer, true);
                          askInAssistant(question);
                      }
                    : undefined,
            }
        );
    });
    const refusedUnder = (parentId: string | null) => (refusal?.parentId === parentId ? refusal.reason : undefined);
</script>

{#snippet item(message: Message, isReply: boolean, isMuted?: boolean)}
    <MessageView
        {message}
        hasActions
        canReply={!isReply && discussion.canPost}
        onReply={() => (replyTo = message.id)}
        onEdit={() => (editing = { id: message.id, body: message.body ?? '' })}
        onDelete={() => void remove(message)}
        {isMuted}
        onMute={() => void mute(message)}
        onAskAgain={assistant && (() => void tryAgain(message))}
        editor={editing?.id === message.id ? editor : undefined}
    />
    {#snippet editor()}
        <DiscussionComposer
            bind:value={() => editing?.body ?? '', (body) => (editing = { id: message.id, body })}
            url={discussion.url}
            send={save(message.id)}
            canCancel
            onCancel={() => void closeEditor()}
            label={t('discussions.composer.label')}
            placeholder={t('discussions.composer.placeholder')}
            submitLabel={t('discussions.composer.save')}
            autofocus
        />
    {/snippet}
{/snippet}

<div class="flex-1 overflow-y-auto p-4 motion-safe:scroll-smooth" bind:this={list}>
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
                    {@render item(message, Boolean(message.parentId), muteOf({ message, replies }))}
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
                                        bind:value={
                                            () => reply,
                                            (text) => {
                                                reply = text;
                                                refusal = undefined;
                                            }
                                        }
                                        url={discussion.url}
                                        send={send(message.id)}
                                        assistant={asking}
                                        error={refusedUnder(message.id)}
                                        canCancel
                                        label={t('discussions.composer.replying_to', {
                                            name: message.author?.name ?? t('discussions.former_user'),
                                        })}
                                        placeholder={t('discussions.composer.reply_placeholder')}
                                        submitLabel={t('discussions.reply')}
                                        autofocus
                                        onCancel={() => void closeReply(message.id)}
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
<div class="border-t p-4" bind:this={composer}>
    <p class="mb-2 text-xs text-muted-foreground empty:hidden" role="status">{status}</p>
    {#if discussion.canPost}
        <DiscussionComposer
            bind:value={
                () => draft.current,
                (text) => {
                    draft.current = text;
                    refusal = undefined;
                }
            }
            url={discussion.url}
            send={send(null)}
            assistant={asking}
            error={refusedUnder(null)}
            label={t('discussions.composer.label')}
            placeholder={t('discussions.composer.placeholder')}
            submitLabel={t('discussions.composer.send')}
            autofocus
        />
    {:else}
        <p class="text-muted-foreground">{t('discussions.composer.read_only')}</p>
    {/if}
</div>
