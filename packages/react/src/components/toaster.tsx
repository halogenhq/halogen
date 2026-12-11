import { colorClass, toastPlacement, toastTranslator, type Status } from '@halogenhq/core';
import { cn } from 'cn';
import { CircleCheckIcon, InfoIcon, OctagonXIcon, TriangleAlertIcon } from 'lucide-react';
import type { ReactNode } from 'react';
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

/** Each status's icon, which stands beside the toast's title in the status's solid (core's colour map). */
const statuses: Record<Status, typeof InfoIcon> = {
    success: CircleCheckIcon,
    warning: TriangleAlertIcon,
    danger: OctagonXIcon,
    info: InfoIcon,
};

/*
 * The registry's region sits at the bottom end and its toasts rise from there. The region moves to the panel's place,
 * above a form's sticky actions (`--toast-offset-bottom`), and on the top edge its toasts drop from it instead.
 */
const REGION =
    'group/toast-region bottom-(--toast-offset-bottom) z-(--layer-toast) data-[side=top]:top-4 data-[side=top]:bottom-auto sm:data-[align=end]:end-4 sm:data-[align=end]:start-auto sm:data-[align=start]:start-4 sm:data-[align=start]:end-auto sm:data-[align=center]:inset-x-0 sm:data-[align=center]:mx-auto';
const TOP =
    'end-0 group-data-[side=top]/toast-region:top-0 group-data-[side=top]/toast-region:bottom-auto group-data-[side=top]/toast-region:origin-top group-data-[side=top]/toast-region:[--offset-y:calc(var(--toast-offset,0px)+var(--toast-index)*var(--gap)+var(--toast-swipe-y,0px))] group-data-[side=top]/toast-region:[transform:translateX(var(--toast-swipe-x,0px))_translateY(calc(var(--toast-swipe-y,0px)+var(--toast-index)*var(--peek)+var(--shrink)*var(--height)))_scale(var(--scale))] group-data-[side=top]/toast-region:data-expanded:[transform:translateX(var(--toast-swipe-x,0px))_translateY(var(--offset-y))] group-data-[side=top]/toast-region:data-starting-style:[transform:translateY(-150%)] group-data-[side=top]/toast-region:[&[data-ending-style]:not([data-swipe-direction])]:[transform:translateY(-150%)] group-data-[side=top]/toast-region:after:top-auto group-data-[side=top]/toast-region:after:bottom-full';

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
            className={REGION}
            aria-label={t('notifications.heading')}
            pendingAnnouncement={t('controls.pending')}
        >
            {(item) => {
                const { status, icon, iconColor, color, actions } = item.data as ToastData;
                const StatusIcon = statuses[status];
                return (
                    <Toast
                        data-halogen-toast={status}
                        data-halogen-color={color ?? undefined}
                        className={cn(TOP, color && colorClass(color, 'surface'))}
                    >
                        <ToastContent className="items-start">
                            <span
                                data-slot="toast-icon"
                                className={cn(
                                    'mt-0.5 shrink-0 [&_svg]:size-4',
                                    colorClass(iconColor ?? status, iconColor ? 'text' : 'solidText'),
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
