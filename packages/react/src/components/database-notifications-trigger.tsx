import type { DatabaseNotifications as Settings } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { BellIcon } from 'lucide-react';
import { useState } from 'react';
import { DatabaseNotifications } from '@/components/database-notifications';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Sheet, SheetContent, SheetTrigger } from '@/components/ui/sheet';
import { useUnreadDatabaseNotificationsCount } from '@/hooks/use-database-notifications';
import { useTranslator } from '@/lib/i18n';

/**
 * The bell in the header of a panel that keeps the users' notifications, with the unread count. A count of `null` says
 * that the store failed, which the server reported, and hides the bell until a later page counts again.
 */
export function DatabaseNotificationsTrigger() {
    const { panel, unreadDatabaseNotificationsCount } = usePage().props;
    const settings = panel.databaseNotifications;
    return settings && unreadDatabaseNotificationsCount !== null ? <Bell settings={settings} /> : null;
}

/** The bell, which opens the drawer, Filament's slide-over. */
function Bell({ settings }: { settings: Settings }) {
    const t = useTranslator();
    const count = useUnreadDatabaseNotificationsCount(settings.pollingInterval);
    const [open, setOpen] = useState(false);

    return (
        <Sheet open={open} onOpenChange={setOpen}>
            <SheetTrigger
                render={
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        className="relative"
                        aria-label={count > 0 ? t('notifications.open', { count }) : t('notifications.heading')}
                    />
                }
            >
                <AliasedIcon alias="topbarOpenDatabaseNotificationsButton" fallback={BellIcon} />
                {count > 0 && (
                    <span
                        aria-hidden="true"
                        className="absolute -end-1 -top-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-primary px-1 text-[0.625rem] font-medium text-primary-foreground tabular-nums"
                    >
                        {count > 99 ? '99+' : count}
                    </span>
                )}
            </SheetTrigger>
            <SheetContent className="gap-0">
                <DatabaseNotifications open={open} onClose={() => setOpen(false)} />
            </SheetContent>
        </Sheet>
    );
}
