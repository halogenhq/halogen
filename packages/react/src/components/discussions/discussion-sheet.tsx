import type { Discussion, DiscussionMessage as Message, DiscussionThread, DiscussionUser } from '@halogenhq/core';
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
import { useRemember } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { MessageCircleIcon } from 'lucide-react';
import { useCallback, useEffect, useEffectEvent, useRef, useState } from 'react';
import { DiscussionComposer } from '@/components/discussions/discussion-composer';
import { DiscussionMessage } from '@/components/discussions/discussion-message';
import { controlSurface } from '@/components/fields/control-state';
import { EmptyState } from '@/components/patterns/empty-state';
import { Button } from '@/components/ui/button';
import { usePolling } from '@/hooks/use-polling';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// In the side panel, beside the page, so that the user keeps editing while it is open.
export function DiscussionSheet({ discussion, seenKey }: { discussion: Discussion; seenKey: string }) {
    const t = useTranslator();
    const { url } = discussion;
    const [messages, setMessages] = useState<Message[]>([]);
    const [before, setBefore] = useState<string | null>(null);
    const [loaded, setLoaded] = useState(false);
    const [status, setStatus] = useState('');
    const [draft, setDraft] = useRemember('', discussionDraftKey(url));
    const [replyTo, setReplyTo] = useState<string | null>(null);
    const [reply, setReply] = useState('');
    const [editing, setEditing] = useState<{ id: string; body: string } | null>(null);
    const known = useRef(new Set<string>());
    // The oldest message shown, back to which each reload reads the discussion again.
    const oldest = useRef<string | null>(null);
    useEffect(() => {
        oldest.current = messages[0]?.id ?? null;
    }, [messages]);

    const remember = useCallback(
        (incoming: Message[], announceNew: boolean) => {
            const fresh = incoming.filter((message) => !known.current.has(message.id));
            for (const message of incoming) known.current.add(message.id);
            setMessages((current) => mergeMessages(current, incoming));
            writeLastSeen(seenKey, incoming.at(-1)?.id);
            const others = fresh.filter((message) => !message.isOwn && !message.deleted);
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
        setBefore(thread.before ?? null);
        setLoaded(true);
    });
    useEffect(() => {
        const controller = new AbortController();
        fetchLoaded(url, oldest.current, controller.signal).then(
            (thread) => show(thread),
            () => {},
        );
        return () => controller.abort();
        // The prop's identity changes with each reload, live or polled.
    }, [url, discussion]);

    const interval = (discussion.pollingInterval ?? 0) * 1000;
    usePolling(interval, () => ({ only: ['discussion'] }), interval > 0);

    async function older() {
        if (!before) return;
        const thread = await fetchThread(url, { before });
        remember(thread.messages, false);
        setBefore(thread.before ?? null);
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
        parentId: string | null,
    ): Promise<boolean> {
        setStatus('');
        try {
            const posted = await postMessage(url, { body, parentId, mentions });
            remember([posted.message], false);
            unnotified(posted.unnotified, picked);
            if (parentId) {
                setReply('');
                setReplyTo(null);
            } else {
                setDraft('');
            }
            return true;
        } catch {
            setStatus(t('discussions.failed'));
            return false;
        }
    }

    async function save(id: string, body: string, mentions: Array<number | string>, picked: DiscussionUser[]) {
        setStatus('');
        try {
            const posted = await editMessage(url, id, { body, mentions });
            remember([posted.message], false);
            unnotified(posted.unnotified, picked);
            setEditing(null);
            return true;
        } catch {
            setStatus(t('discussions.failed'));
            return false;
        }
    }

    async function remove(message: Message) {
        await deleteMessage(url, message.id);
        remember(
            [{ ...message, deleted: true, bodyHtml: '', body: undefined, canEdit: false, canDelete: false }],
            false,
        );
    }

    function item(message: Message, isReply: boolean) {
        const editor =
            editing?.id === message.id ? (
                <DiscussionComposer
                    url={url}
                    value={editing.body}
                    onChange={(body) => setEditing({ id: message.id, body })}
                    onSubmit={(body, mentions, picked) => save(message.id, body, mentions, picked)}
                    onCancel={() => setEditing(null)}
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
            />
        );
    }

    return (
        <>
            <div className="flex-1 overflow-y-auto p-4">
                {before && (
                    <Button
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm mb-4 w-full', controlSurface)}
                        onClick={() => void older()}
                    >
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
                                {item(message, Boolean(message.parentId))}
                                {(replies.length > 0 || replyTo === message.id) && (
                                    <ol
                                        className="mt-3 ms-11 flex flex-col gap-3 border-s ps-3"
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
                                                    onChange={setReply}
                                                    onSubmit={(body, mentions, picked) =>
                                                        send(body, mentions, picked, message.id)
                                                    }
                                                    onCancel={() => setReplyTo(null)}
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
            <div className="border-t p-4">
                <p role="status" className="mb-2 text-xs text-muted-foreground empty:hidden">
                    {status}
                </p>
                {discussion.canPost ? (
                    <DiscussionComposer
                        url={url}
                        value={draft}
                        onChange={setDraft}
                        onSubmit={(body, mentions, picked) => send(body, mentions, picked, null)}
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
