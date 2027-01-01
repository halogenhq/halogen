import { avatarClass, type DiscussionMessage as Message, type DiscussionUser, initials } from '@halogenhq/core';
import DOMPurify from 'dompurify';
import { useMemo, useState, type ReactNode } from 'react';
import { DiscussionAnswer } from '@/components/discussions/discussion-answer';
import { ConfirmDelete, DeletedMessage, MessageActions, MessageLayout } from '@/components/discussions/message-layout';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

type Props = {
    message: Message;
    onReply?: () => void;
    onEdit?: () => void;
    onDelete?: () => void;
    // Whether the reader muted the thread that the message starts, where its replies notify them.
    isMuted?: boolean;
    onMute?: () => void;
    // Asks the assistant once more for an answer that failed.
    onAskAgain?: () => void;
    // The message's editor, in place of its text while the reader edits it.
    editor?: ReactNode;
};

// A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
// rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
// its place among its replies, without its text. Its actions are those that the server says the reader may take. One
// with an `answer` is the assistant's.
export function DiscussionMessage(props: Props) {
    const { message, onDelete, onAskAgain } = props;
    return message.answer ? (
        <DiscussionAnswer message={message} answer={message.answer} onDelete={onDelete} onAskAgain={onAskAgain} />
    ) : (
        <UserMessage {...props} />
    );
}

function UserMessage({ message, onReply, onEdit, onDelete, isMuted, onMute, editor }: Props) {
    const t = useTranslator();
    const html = useMemo(() => DOMPurify.sanitize(message.bodyHtml), [message.bodyHtml]);
    const [confirming, setConfirming] = useState(false);
    const name = message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user'));
    // A panel may name its user with more in brackets, such as their role.
    const [, person, note] = /^(.*?)(\s*\([^()]*\))?$/s.exec(name)!;
    return (
        <MessageLayout
            label={name}
            avatar={<AuthorAvatar author={message.author} />}
            message={message}
            heading={
                <>
                    <span className="font-semibold">{person}</span>
                    <span className="text-muted-foreground">{note}</span>
                </>
            }
        >
            {editor ??
                (message.deleted ? (
                    <DeletedMessage />
                ) : (
                    // Rendered from Markdown and sanitized on the server, and sanitized again here.
                    <div className="rich-content text-sm wrap-anywhere" dangerouslySetInnerHTML={{ __html: html }} />
                ))}
            {!editor && (isMuted !== undefined || (!message.deleted && (onReply || onEdit || onDelete))) && (
                <MessageActions>
                    {confirming ? (
                        <ConfirmDelete id={message.id} onDelete={onDelete} onCancel={() => setConfirming(false)} />
                    ) : (
                        <>
                            {onReply && !message.deleted && (
                                <Button variant="ghost" size="xs" data-message-action="reply" onClick={onReply}>
                                    {t('discussions.reply')}
                                </Button>
                            )}
                            {onEdit && message.canEdit && (
                                <Button variant="ghost" size="xs" data-message-action="edit" onClick={onEdit}>
                                    {t('discussions.edit')}
                                </Button>
                            )}
                            {isMuted !== undefined && (
                                <Button variant="ghost" size="xs" data-message-action="mute" onClick={onMute}>
                                    {t(isMuted ? 'discussions.unmute' : 'discussions.mute')}
                                </Button>
                            )}
                            {onDelete && message.canDelete && (
                                <Button
                                    variant="ghost"
                                    size="xs"
                                    data-message-action="delete"
                                    onClick={() => setConfirming(true)}
                                >
                                    {t('discussions.delete')}
                                </Button>
                            )}
                        </>
                    )}
                </MessageActions>
            )}
        </MessageLayout>
    );
}

function AuthorAvatar({ author }: { author?: DiscussionUser | null }) {
    return (
        <Avatar className="size-8 shrink-0">
            {author?.avatarUrl && <AvatarImage src={author.avatarUrl} alt="" />}
            <AvatarFallback className={author ? avatarClass(author.name) : undefined}>
                {author ? initials(author.name) : ''}
            </AvatarFallback>
        </Avatar>
    );
}
