import { colorClass, type DatabaseNotification, type Notification } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-value';
import { InfiniteScroll } from '@inertiajs/react';
import { BellOffIcon, CircleCheckIcon, CircleXIcon, InfoIcon, TriangleAlertIcon } from 'lucide-react';
import { useId } from 'react';
import { Icon } from '@/components/icon';
import { NotificationActions } from '@/components/notification-actions';
import { Button } from '@/components/ui/button';
import { SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { Skeleton } from '@/components/ui/skeleton';
import { useDatabaseNotifications } from '@/hooks/use-database-notifications';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsWriting } from '@/lib/writes';

const statusIcons = {
    success: CircleCheckIcon,
    warning: TriangleAlertIcon,
    danger: CircleXIcon,
    info: InfoIcon,
};

type DatabaseNotificationsProps = {
    open: boolean;
    onClose: () => void;
};

// Filament's `DatabaseNotifications.php`: newest first, a page at a time as the list scrolls.
export function DatabaseNotifications({ open, onClose }: DatabaseNotificationsProps) {
    const t = useTranslator();
    const {
        notifications,
        count,
        mark,
        remove,
        markAllAsRead,
        clear,
        open: openAction,
    } = useDatabaseNotifications(open);
    const { path: panelPath } = usePanel();
    const writing = useIsWriting();
    const items = notifications?.map((stored) => (
        <Item
            key={stored.id}
            stored={stored}
            panelPath={panelPath}
            onMark={() => mark(stored, !stored.readAt)}
            onRemove={() => remove(stored)}
            onAction={(action, event, run) => openAction(stored, action, event, run)}
            onClose={onClose}
        />
    ));

    return (
        <>
            <SheetHeader className="gap-2 border-b pe-12">
                <SheetTitle>{t('notifications.heading')}</SheetTitle>
                {notifications && notifications.length > 0 && (
                    <div className="flex gap-4">
                        {count > 0 && (
                            <Button
                                variant="link"
                                size="sm"
                                className="h-auto px-0 text-primary-text link-underline"
                                onClick={markAllAsRead}
                            >
                                {t('notifications.mark_all_as_read')}
                            </Button>
                        )}
                        <Button variant="link" size="sm" className="h-auto px-0 text-destructive" onClick={clear}>
                            {t('notifications.clear')}
                        </Button>
                    </div>
                )}
            </SheetHeader>
            <div className="min-h-0 flex-1 overflow-y-auto">
                {notifications === undefined ? (
                    <Loading rows={3} />
                ) : notifications.length === 0 ? (
                    <Empty />
                ) : open ? (
                    // Pages through `databaseNotifications` alone, leaving the page's address as it is. A closing
                    // drawer drops it, as the visit that follows may leave the page that the list was loaded on.
                    <InfiniteScroll
                        data="databaseNotifications"
                        as="ul"
                        preserveUrl
                        onlyNext
                        manual={writing}
                        loading={<Loading rows={1} />}
                    >
                        {items}
                    </InfiniteScroll>
                ) : (
                    <ul>{items}</ul>
                )}
            </div>
        </>
    );
}

type ItemProps = {
    stored: DatabaseNotification;
    panelPath: string;
    onMark: () => void;
    onRemove: () => void;
    onAction: Parameters<typeof NotificationActions>[0]['onAction'];
    onClose: () => void;
};

function Item({ stored, panelPath, onMark, onRemove, onAction, onClose }: ItemProps) {
    const t = useTranslator();
    const title = useId();
    const { notification, readAt } = stored;
    const date = formatDate(stored.createdAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });

    return (
        <li className={cn('flex gap-3 border-b px-4 py-3', !readAt && 'bg-muted/50')}>
            <NotificationIcon notification={notification} />
            <div className="min-w-0 flex-1">
                {/* A long word, such as a URL, breaks rather than widening the drawer, which fills a phone's screen. */}
                <p id={title} className="flex items-center gap-2 text-sm font-medium">
                    {!readAt && <span aria-hidden="true" className="size-2 shrink-0 rounded-full bg-primary" />}
                    <span className="min-w-0 wrap-anywhere">
                        {!readAt && <span className="sr-only">{t('notifications.unread_label')} </span>}
                        {notification.title}
                    </span>
                </p>
                {notification.bodyHtml ? (
                    // Rendered from Markdown and sanitized on the server.
                    <div
                        className="rich-content mt-0.5 wrap-anywhere text-muted-foreground"
                        dangerouslySetInnerHTML={{ __html: notification.bodyHtml }}
                    />
                ) : (
                    notification.body && (
                        <p className="mt-0.5 text-sm wrap-anywhere text-muted-foreground">{notification.body}</p>
                    )
                )}
                {date && (
                    <time
                        dateTime={date.machine}
                        title={date.full}
                        className="mt-1 block text-xs text-muted-foreground"
                    >
                        {date.text}
                    </time>
                )}
                {notification.actions && (
                    <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 empty:hidden">
                        <NotificationActions
                            actions={notification.actions}
                            panelPath={panelPath}
                            onAction={onAction}
                            onClose={onClose}
                        />
                    </div>
                )}
                {/* Each control names its notification, as the list repeats their labels. */}
                <div className="mt-2 flex gap-4">
                    <Button
                        variant="link"
                        size="sm"
                        className="h-auto px-0 text-primary-text link-underline"
                        aria-describedby={title}
                        onClick={onMark}
                    >
                        {readAt ? t('notifications.mark_as_unread') : t('notifications.mark_as_read')}
                    </Button>
                    <Button
                        variant="link"
                        size="sm"
                        className="h-auto px-0 text-destructive"
                        aria-describedby={title}
                        onClick={onRemove}
                    >
                        {t('notifications.remove')}
                    </Button>
                </div>
            </div>
        </li>
    );
}

function NotificationIcon({ notification: { icon, iconColor, status } }: { notification: Notification }) {
    const className = cn('mt-0.5 size-5 shrink-0', colorClass(iconColor ?? status, 'text'));
    if (icon) return <Icon name={icon} aria-hidden="true" className={className} />;
    const StatusIcon = statusIcons[status];
    return <StatusIcon aria-hidden="true" className={className} />;
}

function Loading({ rows }: { rows: number }) {
    const t = useTranslator();
    return (
        <div aria-busy="true" className="flex flex-col gap-4 px-4 py-3">
            <span className="sr-only">{t('notifications.loading')}</span>
            {Array.from({ length: rows }, (_, row) => (
                <div key={row} className="flex gap-3">
                    <Skeleton className="size-5 rounded-full" />
                    <div className="flex flex-1 flex-col gap-2">
                        <Skeleton className="h-4 w-2/3" />
                        <Skeleton className="h-3 w-1/3" />
                    </div>
                </div>
            ))}
        </div>
    );
}

function Empty() {
    const t = useTranslator();
    return (
        <div className="flex flex-col items-center gap-2 px-4 py-12 text-center">
            <BellOffIcon aria-hidden="true" className="size-8 text-muted-foreground" />
            <p className="text-sm font-medium">{t('notifications.empty.heading')}</p>
            <SheetDescription>{t('notifications.empty.description')}</SheetDescription>
        </div>
    );
}
