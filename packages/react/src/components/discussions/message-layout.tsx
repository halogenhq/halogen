import type { DiscussionMessage } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import type { ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// What a user's message and an answer of the assistant have in common.
export function MessageLayout({
    label,
    avatar,
    heading,
    message,
    children,
}: {
    label: string;
    avatar: ReactNode;
    heading: ReactNode;
    message: DiscussionMessage;
    children: ReactNode;
}) {
    const t = useTranslator();
    const date = formatDate(message.createdAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    return (
        <article data-message={message.id} className="flex scroll-m-4 gap-3" aria-label={label}>
            {avatar}
            <div className="min-w-0 flex-1">
                <p className="flex flex-wrap items-baseline gap-x-2 text-sm">
                    <span>{heading}</span>
                    {date && (
                        <time dateTime={date.machine} title={date.full} className="text-xs text-muted-foreground">
                            {date.text}
                        </time>
                    )}
                    {message.editedAt && !message.deleted && (
                        <span className="text-xs text-muted-foreground">({t('discussions.edited')})</span>
                    )}
                </p>
                {children}
            </div>
        </article>
    );
}

export function DeletedMessage() {
    return <p className="text-sm text-muted-foreground italic">{useTranslator()('discussions.deleted')}</p>;
}

export function MessageActions({ children }: { children: ReactNode }) {
    return <div className="-ms-2 mt-1 flex flex-wrap gap-1">{children}</div>;
}

export function ConfirmDelete({ onDelete, onCancel }: { onDelete?: () => void; onCancel: () => void }) {
    const t = useTranslator();
    return (
        <>
            <span className="self-center text-xs text-muted-foreground">{t('discussions.delete_confirm')}</span>
            <Button variant="destructive" size="xs" onClick={onDelete}>
                {t('discussions.delete')}
            </Button>
            <Button variant="ghost" size="xs" onClick={onCancel}>
                {t('discussions.composer.cancel')}
            </Button>
        </>
    );
}
