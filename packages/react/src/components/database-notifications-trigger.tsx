import {
    subscribeToDatabaseNotificationsOpen,
    type DatabaseNotifications as Settings,
    type DatabaseNotificationsPosition,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { BellIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { DatabaseNotifications } from '@/components/database-notifications';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetTrigger } from '@/components/ui/sheet';
import { SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { useUnreadDatabaseNotificationsCount } from '@/hooks/use-database-notifications';
import { useTranslator } from '@/lib/i18n';

// The header and the sidebar's footer both render it, and the one that the panel doesn't place it in renders nothing. A
// count of `null` says that the store failed, which the server reported, and hides the bell until a later page counts
// again.
export function DatabaseNotificationsTrigger({ placement }: { placement: DatabaseNotificationsPosition }) {
    const { panel, unreadDatabaseNotificationsCount } = usePage().props;
    const settings = panel.databaseNotifications;
    if (!settings || unreadDatabaseNotificationsCount === null) return null;
    return (settings.position ?? 'topbar') === placement ? <Bell settings={settings} placement={placement} /> : null;
}

// `openDatabaseNotifications()` from a host's component opens the drawer too.
function Bell({ settings, placement }: { settings: Settings; placement: DatabaseNotificationsPosition }) {
    const t = useTranslator();
    const count = useUnreadDatabaseNotificationsCount(settings.pollingInterval);
    const [open, setOpen] = useState(false);
    useEffect(() => subscribeToDatabaseNotificationsOpen(() => setOpen(true)), []);
    const label = count > 0 ? t('notifications.open', { count }) : t('notifications.heading');
    const shown = count > 99 ? '99+' : count;
    const icon = <AliasedIcon alias="topbarOpenDatabaseNotificationsButton" fallback={BellIcon} />;

    return (
        <Sheet open={open} onOpenChange={setOpen}>
            {placement === 'sidebar' ? (
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SheetTrigger render={<SidebarMenuButton aria-label={label} />}>
                            {icon}
                            <span>{t('notifications.heading')}</span>
                        </SheetTrigger>
                        {count > 0 && <SidebarMenuBadge className="tabular-nums">{shown}</SidebarMenuBadge>}
                    </SidebarMenuItem>
                </SidebarMenu>
            ) : (
                <SheetTrigger
                    render={<Button variant="ghost" size="icon-sm" className="relative" aria-label={label} />}
                >
                    {icon}
                    {count > 0 && (
                        <span
                            aria-hidden="true"
                            className="absolute -end-1 -top-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-primary px-1 text-count text-primary-foreground tabular-nums"
                        >
                            {shown}
                        </span>
                    )}
                </SheetTrigger>
            )}
            {/* The whole width of a phone, where the drawer is the page, and the registry's small sheet from `sm`. */}
            <SheetContent className="gap-0 data-[side=right]:w-full">
                <DatabaseNotifications open={open} onClose={() => setOpen(false)} />
            </SheetContent>
        </Sheet>
    );
}
