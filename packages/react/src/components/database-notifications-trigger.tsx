import {
    subscribeToDatabaseNotificationsOpen,
    type DatabaseNotifications as Settings,
    type DatabaseNotificationsPosition,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { BellIcon } from 'lucide-react';
import { announce } from '@ui-sdk/core';
import { memo, useEffect, useState } from 'react';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { SheetContent } from '@/components/patterns/sheet';
import { NameTip } from '@/components/patterns/tip';
import { Suspense } from '@/components/suspense';
import { Badge } from '@/components/ui/badge';
import { Sheet, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { usePolling } from '@/hooks/use-polling';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// The drawer's code, which the bell starts as the pointer presses it or the focus reaches it, and the drawer waits for.
const load = () => import('@/components/database-notifications');
const DatabaseNotifications = lazyExport(load, 'DatabaseNotifications');
const starts = { onPointerDown: () => void load(), onFocus: () => void load() };

// The header and the sidebar's footer both render it, and the one that the panel doesn't place it in renders nothing. A
// count of `null` says that the store failed, which the server reported, and hides the bell until a later page counts
// again.
export function DatabaseNotificationsTrigger({ placement }: { placement: DatabaseNotificationsPosition }) {
    const { databaseNotifications: settings } = usePanel();
    const { unreadDatabaseNotificationsCount: count = 0 } = usePage().props;
    if (!settings || count === null || (settings.position ?? 'topbar') !== placement) return null;
    return <Bell settings={settings} placement={placement} count={count} />;
}

// `openDatabaseNotifications()` from a host's component opens the drawer too.
const Bell = memo(function Bell({
    settings,
    placement,
    count,
}: {
    settings: Settings;
    placement: DatabaseNotificationsPosition;
    count: number;
}) {
    const t = useTranslator();
    useUnreadDatabaseNotificationsPolling(count, settings.pollingInterval);
    const [open, setOpen] = useState(false);
    useEffect(() => subscribeToDatabaseNotificationsOpen(() => setOpen(true)), []);
    const heading = t('notifications.heading');
    const label = count > 0 ? t('notifications.open', { count }) : t('notifications.heading');
    const shown = count > 99 ? '99+' : count;
    const icon = <AliasedIcon alias="topbarOpenDatabaseNotificationsButton" fallback={BellIcon} />;

    return (
        <Sheet open={open} onOpenChange={setOpen}>
            {placement === 'sidebar' ? (
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SheetTrigger render={<SidebarMenuButton aria-label={label} {...starts} />}>
                            {icon}
                            <span>{heading}</span>
                        </SheetTrigger>
                        {count > 0 && <SidebarMenuBadge className="tabular-nums">{shown}</SidebarMenuBadge>}
                    </SidebarMenuItem>
                </SidebarMenu>
            ) : (
                <NameTip
                    name={label}
                    container={body}
                    render={
                        <SheetTrigger
                            render={<Button variant="ghost" size="icon-sm" className="relative" {...starts} />}
                        />
                    }
                >
                    {icon}
                    {count > 0 && (
                        <Badge
                            aria-hidden="true"
                            className="pointer-events-none absolute -end-1.5 -top-1.5 h-4 min-w-4 px-1 tabular-nums"
                        >
                            {shown}
                        </Badge>
                    )}
                </NameTip>
            )}
            {/* The whole width of a phone, where the drawer is the page, and a sheet from `sm`. */}
            <SheetContent className="gap-0 data-[side=left]:w-full data-[side=left]:sm:max-w-105 data-[side=right]:w-full data-[side=right]:sm:max-w-105">
                <Suspense
                    fallback={
                        <SheetHeader className="border-b pe-12">
                            <SheetTitle>{heading}</SheetTitle>
                        </SheetHeader>
                    }
                >
                    <DatabaseNotifications open={open} onClose={() => setOpen(false)} />
                </Suspense>
            </SheetContent>
        </Sheet>
    );
});

// Every page carries the count, and the bell reloads it alone. UI SDK's live region reads out a rise that a poll finds.
function useUnreadDatabaseNotificationsPolling(count: number, pollingInterval: number | null | undefined) {
    const t = useTranslator();
    usePolling(
        pollingInterval ?? 0,
        () => ({
            only: ['unreadDatabaseNotificationsCount'],
            onSuccess: (page) => {
                const after = page.props.unreadDatabaseNotificationsCount ?? 0;
                if (after > count) announce(t('notifications.unread', { count: after }));
            },
        }),
        !!pollingInterval,
    );
}
