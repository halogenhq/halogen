import { toastPlacement, toastTranslator, type Color, type Status } from '@halogenhq/core';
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

/** The tint of a toast's background and border in its color, on which its text keeps 4.5:1. */
const tints: Record<Color, string> = {
    primary: 'border-primary/30 bg-primary-subtle',
    gray: 'bg-gray-subtle',
    success: 'border-success/30 bg-success-subtle',
    warning: 'border-warning/40 bg-warning-subtle',
    danger: 'border-danger/30 bg-danger-subtle',
    info: 'border-info/30 bg-info-subtle',
};

/**
 * The panel's toasts, where the panel places them (`Panel::notifications_position`), the bottom end unless it says, on a
 * popover surface or tinted in the notification's color: the status's icon or the notification's own in its color, the
 * title, the body, as text or as the HTML that the server rendered from Markdown and sanitized, the actions, the
 * renderer's own button, such as Retry, and the close button. The region is named and its pending work announced in
 * the panel's language.
 */
export function Toaster() {
    const t = toastTranslator();
    const { side, align } = toastPlacement();
    return (
        <ToastRegion
            toaster={toaster}
            side={side}
            align={align}
            aria-label={t('notifications.heading')}
            pendingAnnouncement={t('controls.pending')}
        >
            {(item) => {
                const { status, icon, iconColor, color, actions } = item.data as ToastData;
                const StatusIcon = statuses[status].icon;
                return (
                    <Toast className={cn(color && tints[color])}>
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
                                {/* The muted gray loses 4.5:1 against a tinted background. */}
                                <ToastDescription className={cn(color && 'text-foreground/80')} />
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
