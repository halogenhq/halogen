import type { DiscussionMessage } from '@halogenhq/core';
import { focusMessage } from '@halogenhq/core/discussions';
import { formatDate } from '@halogenhq/core/formatted-date';
import { useId, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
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
        <article
            data-message={message.id}
            tabIndex={-1}
            className="flex scroll-m-4 gap-3 rounded-md outline-offset-4"
            aria-label={label}
        >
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

// Asks in the place of the actions of the message of `id`.
export function ConfirmDelete({ id, onDelete, onCancel }: { id: string; onDelete?: () => void; onCancel: () => void }) {
    const t = useTranslator();
    const question = useId();
    return (
        <div role="group" aria-labelledby={question} className="flex flex-wrap gap-1">
            <span id={question} className="self-center text-xs text-muted-foreground">
                {t('discussions.delete_confirm')}
            </span>
            <Button variant="destructive" size="xs" onClick={onDelete}>
                {t('discussions.delete')}
            </Button>
            <Button
                variant="ghost"
                size="xs"
                autoFocus
                onClick={() => {
                    flushSync(onCancel);
                    focusMessage(id, 'delete');
                }}
            >
                {t('discussions.composer.cancel')}
            </Button>
        </div>
    );
}
