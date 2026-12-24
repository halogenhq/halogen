import { avatarClass, type DiscussionMessage as Message, type DiscussionUser, initials } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import DOMPurify from 'dompurify';
import { useMemo, useState, type ReactNode } from 'react';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/patterns/button';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
// rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
// its place among its replies, without its text. Its actions are those that the server says the reader may take.
export function DiscussionMessage({
    message,
    onReply,
    onEdit,
    onDelete,
    editor,
    children,
}: {
    message: Message;
    onReply?: () => void;
    onEdit?: () => void;
    onDelete?: () => void;
    // The message's editor, in place of its text while the reader edits it.
    editor?: ReactNode;
    // Its replies.
    children?: ReactNode;
}) {
    const t = useTranslator();
    const date = formatDate(message.createdAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    const html = useMemo(() => DOMPurify.sanitize(message.bodyHtml), [message.bodyHtml]);
    const [confirming, setConfirming] = useState(false);
    const name = message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user'));
    // A panel may name its user with more in brackets, such as their role.
    const [, person, note] = /^(.*?)(\s*\([^()]*\))?$/s.exec(name)!;
    return (
        <article className="flex gap-3" aria-label={name}>
            <AuthorAvatar author={message.author} />
            <div className="min-w-0 flex-1">
                <p className="flex flex-wrap items-baseline gap-x-2 text-sm">
                    <span>
                        <span className="font-semibold">{person}</span>
                        <span className="text-muted-foreground">{note}</span>
                    </span>
                    {date && (
                        <time dateTime={date.machine} title={date.full} className="text-xs text-muted-foreground">
                            {date.text}
                        </time>
                    )}
                    {message.editedAt && !message.deleted && (
                        <span className="text-xs text-muted-foreground">({t('discussions.edited')})</span>
                    )}
                </p>
                {editor ??
                    (message.deleted ? (
                        <p className="text-sm text-muted-foreground italic">{t('discussions.deleted')}</p>
                    ) : (
                        // Rendered from Markdown and sanitized on the server, and sanitized again here.
                        <div
                            className="rich-content text-sm wrap-anywhere"
                            dangerouslySetInnerHTML={{ __html: html }}
                        />
                    ))}
                {!editor && !message.deleted && (onReply || onEdit || onDelete) && (
                    <div className="-ms-2 mt-1 flex flex-wrap gap-1">
                        {confirming ? (
                            <>
                                <span className="self-center text-xs text-muted-foreground">
                                    {t('discussions.delete_confirm')}
                                </span>
                                <Button variant="destructive" size="xs" onClick={onDelete}>
                                    {t('discussions.delete')}
                                </Button>
                                <Button variant="ghost" size="xs" onClick={() => setConfirming(false)}>
                                    {t('discussions.composer.cancel')}
                                </Button>
                            </>
                        ) : (
                            <>
                                {onReply && (
                                    <Button variant="ghost" size="xs" onClick={onReply}>
                                        {t('discussions.reply')}
                                    </Button>
                                )}
                                {onEdit && message.canEdit && (
                                    <Button variant="ghost" size="xs" onClick={onEdit}>
                                        {t('discussions.edit')}
                                    </Button>
                                )}
                                {onDelete && message.canDelete && (
                                    <Button variant="ghost" size="xs" onClick={() => setConfirming(true)}>
                                        {t('discussions.delete')}
                                    </Button>
                                )}
                            </>
                        )}
                    </div>
                )}
                {children}
            </div>
        </article>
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
