import {
    errorMessage,
    type Discussion,
    type DiscussionAssistant,
    type DiscussionMessage as Message,
    type DiscussionThread,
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
import { usePage } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { MessageCircleIcon } from 'lucide-react';
import { useCallback, useEffect, useEffectEvent, useRef, useState, useSyncExternalStore } from 'react';
import { flushSync } from 'react-dom';
import { askInAssistant } from '@/components/assistant/assistant-button';
import { DiscussionComposer } from '@/components/discussions/discussion-composer';
import { DiscussionMessage } from '@/components/discussions/discussion-message';
import { EmptyState } from '@/components/patterns/empty-state';
import { Button } from '@/components/patterns/button';
import { useIsLive, usePolling } from '@/hooks/use-polling';
import { useRememberedDraft } from '@/hooks/use-remembered-draft';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';

const NEWS = {
    running: 'discussions.assistant.running',
    completed: 'assistant.answered',
    failed: 'discussions.assistant.failed',
} as const;

// In the side panel, beside the page, so that the user keeps editing while it is open.
export function DiscussionSheet({ discussion, seenKey }: { discussion: Discussion; seenKey: string }) {
    const t = useTranslator();
    const { url } = discussion;
    const [messages, setMessages] = useState<Message[]>([]);
    const [before, setBefore] = useState<string | null>(null);
    const [loaded, setLoaded] = useState(false);
    const [status, setStatus] = useState('');
    const [draft, setDraft] = useRememberedDraft(discussionDraftKey(url));
    const [replyTo, setReplyTo] = useState<string | null>(null);
    const [reply, setReply] = useState('');
    const [editing, setEditing] = useState<{ id: string; body: string } | null>(null);
    const [assistant, setAssistant] = useState<DiscussionAssistant>();
    // Why the server took no question, under the message that it answers or under none.
    const [refusal, setRefusal] = useState<{ parentId: string | null; reason: string }>();
    const { modelLabel } = usePage<{ resource?: Resource }>().props.resource ?? {};
    const { assistant: sidePanelAssistant } = usePanel();
    const offers = useSyncExternalStore(subscribeToContextOffers, contextOffers, contextOffers);
    const record = sidePanelAssistant && offers.find((offer) => offer.type === 'record');
    const known = useRef(new Set<string>());
    // The oldest message shown, back to which each reload reads the discussion again.
    const oldest = useRef<string | null>(null);
    useEffect(() => {
        oldest.current = messages[0]?.id ?? null;
    }, [messages]);
    const list = useRef<HTMLDivElement>(null);
    // The message to bring into view once it is drawn.
    const wanted = useRef<string>(undefined);
    useEffect(() => {
        if (wanted.current) bringIntoView(list.current, wanted.current);
        wanted.current = undefined;
    }, [messages]);
    const hasAsked = useRef(false);

    const remember = useCallback(
        (incoming: Message[], announceNew: boolean) => {
            const fresh = incoming.filter((message) => !known.current.has(message.id));
            for (const message of incoming) known.current.add(message.id);
            setMessages((current) => mergeMessages(current, incoming));
            writeLastSeen(seenKey, newestSeen(incoming));
            const others = fresh.filter((message) => !message.isOwn && !message.deleted && !message.answer);
            if (!announceNew || others.length === 0) return;
            announce(
                others.length === 1
                    ? t('discussions.new_message', { name: others[0].author?.name ?? t('discussions.former_user') })
                    : t('discussions.new_messages', { count: others.length }),
            );
        },
        [seenKey, t],
    );

    // The newest messages as the sheet opens, and as the page's `discussion` prop reloads, every message shown again,
    // so that an edit or a delete of one that an older page brought shows too.
    const show = useEffectEvent((thread: DiscussionThread) => {
        remember(thread.messages, loaded);
        setMessages((current) => reloadMessages(current, thread.messages));
        setAssistant(thread.assistant);
        const news = loaded ? answerNews(messages, thread.messages) : undefined;
        wanted.current = answerToShow(messages, thread.messages, hasAsked.current, (id) => isInView(list.current, id));
        hasAsked.current = false;
        if (news) announce(t(NEWS[news]));
        setBefore(thread.before ?? null);
        setLoaded(true);
    });
    // The live event of a write leaves out who made it.
    const [writes, setWrites] = useState(0);
    useEffect(() => {
        const controller = new AbortController();
        fetchLoaded(url, oldest.current, controller.signal).then(
            (thread) => show(thread),
            () => {},
        );
        return () => controller.abort();
        // The prop's identity changes with each reload, live or polled.
    }, [url, discussion, writes]);

    const interval = (discussion.pollingInterval ?? 0) * 1000;
    const isLive = useIsLive(['discussion']);
    usePolling(interval, () => ({ only: ['discussion'] }), interval > 0 && !isLive);

    async function older() {
        if (!before) return;
        const thread = await fetchThread(url, { before });
        flushSync(() => {
            remember(thread.messages, false);
            setBefore(thread.before ?? null);
        });
        if (!thread.before && thread.messages[0]) focusMessage(thread.messages[0].id);
    }

    function unnotified(keys: Array<number | string>, picked: DiscussionUser[]) {
        if (keys.length === 0) return;
        const names = keys.map((key) => picked.find((user) => user.id === key)?.name ?? String(key));
        setStatus(t('discussions.unnotified', { count: names.length, names: names.join(', ') }));
    }

    async function send(
        body: string,
        mentions: Array<number | string>,
        picked: DiscussionUser[],
        asksAssistant: boolean,
        parentId: string | null,
    ): Promise<boolean> {
        setStatus('');
        setRefusal(undefined);
        try {
            const posted = await postMessage(url, {
                body,
                parentId,
                mentions,
                ...(asksAssistant && { asksAssistant }),
            });
            wanted.current = posted.message.id;
            remember([posted.message], false);
            announce(t('discussions.sent'));
            unnotified(posted.unnotified, picked);
            if (parentId) {
                setReply('');
                flushSync(() => setReplyTo(null));
                focusMessage(posted.message.id);
            } else {
                setDraft('');
            }
            if (asksAssistant) {
                hasAsked.current = true;
                setWrites((count) => count + 1);
            }
            return true;
        } catch (failure) {
            const reason = asksAssistant && errorMessage(failure);
            if (reason) setRefusal({ parentId, reason });
            else setStatus(t('discussions.failed'));
            return false;
        }
    }

    async function save(id: string, body: string, mentions: Array<number | string>, picked: DiscussionUser[]) {
        setStatus('');
        try {
            const posted = await editMessage(url, id, { body, mentions });
            remember([posted.message], false);
            announce(t('discussions.saved'));
            unnotified(posted.unnotified, picked);
            flushSync(() => setEditing(null));
            focusMessage(id, 'edit');
            return true;
        } catch {
            setStatus(t('discussions.failed'));
            return false;
        }
    }

    // The control that the user pressed goes with the answer that it was on.
    const composer = useRef<HTMLDivElement>(null);
    const focusComposer = () => composer.current?.querySelector('textarea')?.focus();

    async function tryAgain(message: Message) {
        setStatus('');
        try {
            await askAgain(url, message.id);
            focusComposer();
            hasAsked.current = true;
            setWrites((count) => count + 1);
        } catch (failure) {
            setStatus(errorMessage(failure) ?? t('discussions.failed'));
        }
    }

    async function remove(message: Message) {
        await deleteMessage(url, message.id);
        if (isUnfinished(message)) {
            focusComposer();
            setMessages((current) => current.filter((each) => each.id !== message.id));
            setWrites((count) => count + 1);
            return;
        }
        flushSync(() =>
            remember(
                [{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }],
                false,
            ),
        );
        focusMessage(message.id);
        announce(t('discussions.deleted'));
    }

    async function mute(message: Message) {
        setStatus('');
        const isMuted = !message.isMuted;
        try {
            await muteThread(url, message.id, isMuted);
            remember([{ ...message, isMuted }], false);
            void toast({
                status: 'success',
                title: t(isMuted ? 'discussions.muted' : 'discussions.unmuted'),
                body: isMuted ? t('discussions.muted.body') : undefined,
            });
        } catch (failure) {
            setStatus(errorMessage(failure) ?? t('network.write_failed'));
        }
    }

    function item(message: Message, isReply: boolean, isMuted?: boolean) {
        const editor =
            editing?.id === message.id ? (
                <DiscussionComposer
                    url={url}
                    value={editing.body}
                    onChange={(body) => setEditing({ id: message.id, body })}
                    onSubmit={(body, mentions, picked) => save(message.id, body, mentions, picked)}
                    onCancel={() => {
                        flushSync(() => setEditing(null));
                        focusMessage(message.id, 'edit');
                    }}
                    label={t('discussions.composer.label')}
                    placeholder={t('discussions.composer.placeholder')}
                    submitLabel={t('discussions.composer.save')}
                    autoFocus
                />
            ) : undefined;
        return (
            <DiscussionMessage
                message={message}
                editor={editor}
                onReply={!isReply && discussion.canPost ? () => setReplyTo(message.id) : undefined}
                onEdit={() => setEditing({ id: message.id, body: message.body ?? '' })}
                onDelete={() => void remove(message)}
                isMuted={isMuted}
                onMute={() => void mute(message)}
                onAskAgain={assistant && (() => void tryAgain(message))}
            />
        );
    }

    const asking = assistant && {
        ...assistant,
        label: modelLabel ?? '',
        onAskPrivately: record
            ? (question: string) => {
                  shareContext(record, true);
                  askInAssistant(question);
              }
            : undefined,
    };
    const refusedUnder = (parentId: string | null) => (refusal?.parentId === parentId ? refusal.reason : undefined);

    return (
        <>
            <div ref={list} className="flex-1 overflow-y-auto p-4 motion-safe:scroll-smooth">
                {before && (
                    <Button variant="outline" size="sm" className="mb-4 w-full" onClick={() => void older()}>
                        {t('discussions.load_older')}
                    </Button>
                )}
                {loaded && messages.length === 0 ? (
                    <EmptyState
                        size="compact"
                        titleAs="p"
                        icon={<MessageCircleIcon />}
                        title={t('discussions.empty')}
                        description={t('discussions.empty_description')}
                    />
                ) : (
                    <ol className="flex flex-col gap-5">
                        {threads(messages).map(({ message, replies }) => (
                            <li key={message.id}>
                                {item(message, Boolean(message.parentId), muteOf({ message, replies }))}
                                {(replies.length > 0 || replyTo === message.id) && (
                                    <ol
                                        className="mt-5 ms-11 flex flex-col gap-5"
                                        aria-label={t('discussions.replies', { count: replies.length })}
                                    >
                                        {replies.map((each) => (
                                            <li key={each.id}>{item(each, true)}</li>
                                        ))}
                                        {replyTo === message.id && (
                                            <li>
                                                <DiscussionComposer
                                                    url={url}
                                                    value={reply}
                                                    onChange={(text) => {
                                                        setReply(text);
                                                        setRefusal(undefined);
                                                    }}
                                                    onSubmit={(body, mentions, picked, asks) =>
                                                        send(body, mentions, picked, asks, message.id)
                                                    }
                                                    assistant={asking}
                                                    error={refusedUnder(message.id)}
                                                    onCancel={() => {
                                                        flushSync(() => setReplyTo(null));
                                                        focusMessage(message.id, 'reply');
                                                    }}
                                                    label={t('discussions.composer.replying_to', {
                                                        name: message.author?.name ?? t('discussions.former_user'),
                                                    })}
                                                    placeholder={t('discussions.composer.reply_placeholder')}
                                                    submitLabel={t('discussions.reply')}
                                                    autoFocus
                                                />
                                            </li>
                                        )}
                                    </ol>
                                )}
                            </li>
                        ))}
                    </ol>
                )}
            </div>
            <div ref={composer} className="border-t p-4">
                <p role="status" className="mb-2 text-xs text-muted-foreground empty:hidden">
                    {status}
                </p>
                {discussion.canPost ? (
                    <DiscussionComposer
                        url={url}
                        value={draft}
                        onChange={(text) => {
                            setDraft(text);
                            setRefusal(undefined);
                        }}
                        onSubmit={(body, mentions, picked, asks) => send(body, mentions, picked, asks, null)}
                        assistant={asking}
                        error={refusedUnder(null)}
                        label={t('discussions.composer.label')}
                        placeholder={t('discussions.composer.placeholder')}
                        submitLabel={t('discussions.composer.send')}
                        autoFocus
                    />
                ) : (
                    <p className="text-muted-foreground">{t('discussions.composer.read_only')}</p>
                )}
            </div>
        </>
    );
}
