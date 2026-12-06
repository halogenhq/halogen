import { toastTranslator, type Status } from '@halogenhq/core';
import { cn } from 'cn';
import { CircleCheckIcon, InfoIcon, OctagonXIcon, TriangleAlertIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { textColor } from '@/components/columns/color';
import {
    Toast,
    ToastAction,
    ToastClose,
    ToastContent,
    ToastDescription,
    ToastRegion,
    ToastTitle,
    createToaster,
} from '@/components/ui/toast';
import type { ToastData } from '@/lib/toast';

/**
 * The panel's queue of toasts, which `toast()` (`lib/toast`) adds to. It keeps a toast until a region shows it, so a
 * toast added while the `Toaster` still loads shows once it mounts.
 */
export const toaster = createToaster<ReactNode>();

/** Each status's icon in its solid color (`@halogenhq/core/tokens.css`), which stands beside the toast's title. */
const statuses: Record<Status, { icon: typeof InfoIcon; color: string }> = {
    success: { icon: CircleCheckIcon, color: 'text-success' },
    warning: { icon: TriangleAlertIcon, color: 'text-warning' },
    danger: { icon: OctagonXIcon, color: 'text-danger' },
    info: { icon: InfoIcon, color: 'text-info' },
};

/**
 * The panel's toasts, bottom end on a popover surface: the status's icon or the notification's own in its color, the
 * title, the body, the actions, the renderer's own button, such as Retry, and the close button. The region is named
 * and its pending work announced in the panel's language.
 */
export function Toaster() {
    const t = toastTranslator();
    return (
        <ToastRegion
            toaster={toaster}
            aria-label={t('notifications.heading')}
            pendingAnnouncement={t('controls.pending')}
        >
            {(item) => {
                const { status, icon, iconColor, actions } = item.data as ToastData;
                const StatusIcon = statuses[status].icon;
                return (
                    <Toast>
                        <ToastContent className="items-start">
                            <span
                                data-slot="toast-icon"
                                className={cn(
                                    'mt-0.5 shrink-0 [&_svg]:size-4',
                                    iconColor ? textColor(iconColor) : statuses[status].color,
                                )}
                            >
                                {icon ?? <StatusIcon aria-hidden="true" />}
                            </span>
                            <div className="flex min-w-0 flex-1 flex-col gap-1">
                                <ToastTitle className="font-semibold" />
                                <ToastDescription />
                                {actions}
                            </div>
                            <ToastAction />
                            <ToastClose aria-label={t('layout.close')} />
                        </ToastContent>
                    </Toast>
                );
            }}
        </ToastRegion>
    );
}
