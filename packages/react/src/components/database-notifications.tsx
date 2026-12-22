import { colorClass, type DatabaseNotification, type Notification } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { InfiniteScroll } from '@inertiajs/react';
import {
    BellOffIcon,
    CircleCheckIcon,
    CircleXIcon,
    EllipsisIcon,
    InfoIcon,
    MailIcon,
    MailOpenIcon,
    Trash2Icon,
    TriangleAlertIcon,
} from 'lucide-react';
import { type ComponentProps, type ReactNode, useId } from 'react';
import { Icon } from '@/components/icon';
import { mainAction, NotificationActions, NotificationLink } from '@/components/notification-actions';
import { EmptyState } from '@/components/patterns/empty-state';
import { NameTip, SharedTips, Tip } from '@/components/patterns/tip';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { SheetHeader, SheetTitle } from '@/components/ui/sheet';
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
            <SheetHeader className="min-h-13 flex-row flex-wrap items-center gap-x-2 border-b py-1 pe-12">
                <SheetTitle className="me-auto">{t('notifications.heading')}</SheetTitle>
                {notifications && notifications.length > 0 && (
                    <>
                        {count > 0 && (
                            <Button
                                variant="link"
                                size="sm"
                                className="relative px-0 text-primary-text link-underline hit-area"
                                onClick={markAllAsRead}
                            >
                                {t('notifications.mark_all_as_read')}
                            </Button>
                        )}
                        <DropdownMenu>
                            <DropdownMenuTrigger render={<QuietButton aria-label={t('actions.more')} />}>
                                <EllipsisIcon aria-hidden="true" />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="w-auto min-w-40">
                                <DropdownMenuItem variant="destructive" onClick={clear}>
                                    {t('notifications.clear')}
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </>
                )}
            </SheetHeader>
            <div className="min-h-0 flex-1 overflow-y-auto">
                {notifications === undefined ? (
                    <Loading rows={3} />
                ) : notifications.length === 0 ? (
                    <EmptyState
                        size="compact"
                        icon={<BellOffIcon />}
                        title={t('notifications.empty.heading')}
                        titleAs="p"
                        description={t('notifications.empty.description')}
                    />
                ) : (
                    <SharedTips>
                        {open ? (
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
                    </SharedTips>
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

    const main = mainAction(notification.actions);
    const others = notification.actions?.filter((action) => action !== main);

    return (
        <li className={cn('flex gap-3 border-b px-4 py-3', !readAt && 'bg-muted/50')}>
            <NotificationIcon notification={notification} />
            <div className="min-w-0 flex-1">
                <div className="flex items-baseline gap-2">
                    {/* A long word, such as a URL, breaks rather than widening the drawer, which fills a phone's screen. */}
                    <p id={title} className="flex min-w-0 flex-1 items-baseline gap-2 text-sm font-medium">
                        {!readAt && (
                            <span
                                aria-hidden="true"
                                className="size-2 shrink-0 self-start rounded-full bg-primary mt-1.5"
                            />
                        )}
                        <span className="min-w-0 wrap-anywhere">
                            {!readAt && <span className="sr-only">{t('notifications.unread_label')} </span>}
                            {main ? (
                                <Tip
                                    text={main.tooltip ?? main.label}
                                    render={
                                        <NotificationLink
                                            action={main}
                                            panelPath={panelPath}
                                            onAction={onAction}
                                            onClose={onClose}
                                            className="relative inline-block rounded-sm text-start outline-none hit-area hover:underline hover:underline-offset-4 focus-visible:ring-3 focus-visible:ring-ring/50"
                                        />
                                    }
                                >
                                    {notification.title}
                                </Tip>
                            ) : (
                                notification.title
                            )}
                        </span>
                    </p>
                    {date && (
                        <Tip
                            text={date.full}
                            render={<time dateTime={date.machine} className="shrink-0 text-xs text-muted-foreground" />}
                        >
                            {date.text}
                        </Tip>
                    )}
                </div>
                <div className="flex gap-2">
                    <div className="min-w-0 flex-1">
                        {notification.bodyHtml ? (
                            // Rendered from Markdown and sanitized on the server.
                            <div
                                className="rich-content mt-0.5 wrap-anywhere text-muted-foreground"
                                dangerouslySetInnerHTML={{ __html: notification.bodyHtml }}
                            />
                        ) : (
                            notification.body && (
                                <p className="mt-0.5 text-sm wrap-anywhere text-muted-foreground">
                                    {notification.body}
                                </p>
                            )
                        )}
                        {others && (
                            <div className="mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 empty:hidden">
                                <NotificationActions
                                    actions={others}
                                    panelPath={panelPath}
                                    onAction={onAction}
                                    onClose={onClose}
                                />
                            </div>
                        )}
                    </div>
                    {/* Each control names its notification, as the list repeats their labels. */}
                    <div className="-me-1.5 flex shrink-0">
                        <Control
                            label={readAt ? t('notifications.mark_as_unread') : t('notifications.mark_as_read')}
                            describedBy={title}
                            onClick={onMark}
                        >
                            {readAt ? <MailIcon aria-hidden="true" /> : <MailOpenIcon aria-hidden="true" />}
                        </Control>
                        <Control label={t('notifications.remove')} describedBy={title} onClick={onRemove}>
                            <Trash2Icon aria-hidden="true" />
                        </Control>
                    </div>
                </div>
            </div>
        </li>
    );
}

function Control({
    label,
    describedBy,
    onClick,
    children,
}: {
    label: string;
    describedBy: string;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <NameTip name={label} render={<QuietButton aria-describedby={describedBy} onClick={onClick} />}>
            {children}
        </NameTip>
    );
}

function QuietButton(props: ComponentProps<typeof Button>) {
    return (
        <Button
            variant="ghost"
            size="icon-sm"
            className="text-muted-foreground pointer-coarse:size-(--control-h)"
            {...props}
        />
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
