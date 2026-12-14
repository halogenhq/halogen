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
import { useRemember, usePoll } from '@inertiajs/react';
import { DialogContent } from '@ui-sdk/react/dialog';
import { announce } from '@ui-sdk/core';
import { XIcon } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { DiscussionComposer } from '@/components/discussions/discussion-composer';
import { DiscussionMessage } from '@/components/discussions/discussion-message';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Sheet, SheetClose, SheetDescription, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * A page's discussion in a sheet beside the page, which leaves the page usable, so that the user keeps editing while it
 * is open, and fills the screen below `sm`. It loads the newest messages, then older ones on request, groups replies
 * under their messages one level deep, and reloads every message it shows as the page's `discussion` prop does: on the
 * context's channel in a panel that broadcasts, or by polling while it is open. A polite live region reads out the others' new messages, and
 * the composer keeps its draft per discussion in Inertia's remembered state and the focus once a message is sent.
 */
export function DiscussionSheet({
    discussion,
    seenKey,
    onClose,
}: {
    discussion: Discussion;
    seenKey: string;
    onClose: () => void;
}) {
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
    useEffect(() => {
        const controller = new AbortController();
        fetchLoaded(url, oldest.current, controller.signal).then(
            (thread) => {
                remember(thread.messages, loaded);
                setBefore(thread.before ?? null);
                setLoaded(true);
            },
            () => {},
        );
        return () => controller.abort();
        // The prop's identity changes with each reload, live or polled.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [url, discussion]);

    const interval = (discussion.pollingInterval ?? 0) * 1000;
    const poll = usePoll(interval, { only: ['discussion'] }, { autoStart: false });
    useEffect(() => {
        if (!interval) return;
        poll.start();
        return () => poll.stop();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [interval]);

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
        <Sheet open modal={false} onOpenChange={(open) => !open && onClose()}>
            {/*
              The registry's SheetContent always draws a backdrop, which would cover the page that a non-modal sheet
              leaves usable, so the sheet's content is UI SDK's, without one, as its non-modal dialog is documented.
            */}
            <DialogContent
                data-halogen-sheet=""
                className="fixed inset-0 flex flex-col bg-popover text-sm text-popover-foreground shadow-lg sm:inset-y-0 sm:end-0 sm:start-auto sm:w-full sm:max-w-md sm:border-s"
            >
                <div className="flex items-start gap-2 border-b p-4">
                    <div className="min-w-0 flex-1">
                        <SheetTitle>{t('discussions.title')}</SheetTitle>
                        <SheetDescription>{t('discussions.description')}</SheetDescription>
                    </div>
                    <SheetClose render={<Button variant="ghost" size="icon-sm" aria-label={t('layout.close')} />}>
                        <XIcon aria-hidden="true" />
                    </SheetClose>
                </div>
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
                        <div className="py-8 text-center">
                            <p className="font-medium">{t('discussions.empty')}</p>
                            <p className="text-muted-foreground">{t('discussions.empty_description')}</p>
                        </div>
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
            </DialogContent>
        </Sheet>
    );
}
