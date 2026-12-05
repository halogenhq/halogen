import { cn } from 'cn';
import { CircleCheckIcon, InfoIcon, OctagonXIcon, TriangleAlertIcon } from 'lucide-react';
import { useEffect } from 'react';
import { textColor } from '@/components/columns/color';
import {
    Toast,
    ToastAction,
    ToastClose,
    ToastContent,
    ToastDescription,
    ToastPortal,
    ToastProvider,
    ToastTitle,
    ToastViewport,
    toast,
    useToastManager,
} from '@/components/ui/toast';
import { toasterMounted, toastTranslator, type ToastData } from '@/lib/toast';
import type { Status } from '@/types';

/** Each status's icon in its solid color (`css/app.css`), which stands beside the toast's title. */
const statuses: Record<Status, { icon: typeof InfoIcon; color: string }> = {
    success: { icon: CircleCheckIcon, color: 'text-success' },
    warning: { icon: TriangleAlertIcon, color: 'text-warning' },
    danger: { icon: OctagonXIcon, color: 'text-danger' },
    info: { icon: InfoIcon, color: 'text-info' },
};

/**
 * The panel's toasts (`lib/toast`), bottom right on a popover surface: the status's icon or the notification's own in
 * its color, the title, the body, the actions, the renderer's own button, such as Retry, and the close button.
 */
export function Toaster() {
    // Runs after the provider's own effect, which subscribes to the manager, so a waiting toast reaches it.
    useEffect(toasterMounted, []);
    return (
        <ToastProvider toastManager={toast}>
            <ToastPortal>
                <Toasts />
            </ToastPortal>
        </ToastProvider>
    );
}

function Toasts() {
    const { toasts } = useToastManager<ToastData>();
    const t = toastTranslator();
    return (
        <ToastViewport aria-label={t('notifications.heading')}>
            {toasts.map((item) => {
                const { status, icon, iconColor, actions } = item.data ?? { status: 'info' };
                const StatusIcon = statuses[status].icon;
                return (
                    <Toast key={item.id} toast={item}>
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
            })}
        </ToastViewport>
    );
}
