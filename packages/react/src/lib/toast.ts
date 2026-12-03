import type { Page } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { createElement } from 'react';
import type { Notification, SharedData } from '@/types';

// Sonner and its `Toaster` load on the first toast instead of with the shell chunk, which keeps them out of the first
// page load. Sonner replays the toasts it already holds to a `Toaster` that subscribes later, so none is lost.
let requested = false;
const listeners = new Set<() => void>();

// The `Toaster` renders beside the page rather than inside it, so it can't read the page's props: the panel's path,
// which tells an action's URL into the panel from any other, follows the visits.
let panelPath: string | undefined;
router.on('navigate', ({ detail: { page } }: { detail: { page: Page<SharedData> } }) => {
    panelPath = page.props.panel?.path;
});

/** Subscribes to the first toast, for `useSyncExternalStore`. */
export function subscribeToToasts(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Whether a toast has been shown, so the `Toaster` should be mounted. */
export function hasToasts(): boolean {
    return requested;
}

/**
 * Shows a toast in the panel's `Toaster`: its icon in its color, its body and its actions, for its duration. A
 * persistent toast stays until the user closes it, and picking an action closes it.
 */
export async function toast({ status, title, body, icon, iconColor, duration, actions }: Notification): Promise<void> {
    if (!requested) {
        requested = true;
        listeners.forEach((listener) => listener());
    }
    const [{ toast }, { textColor }, parts] = await Promise.all([
        import('sonner'),
        import('@/components/columns/color'),
        icon || actions?.length
            ? Promise.all([import('@/components/icon'), import('@/components/notification-actions')])
            : null,
    ]);
    const show = { success: toast.success, warning: toast.warning, danger: toast.error, info: toast.info }[status];
    const [iconModule, actionsModule] = parts ?? [];
    const persistent = duration === 'persistent';
    const id = show(title, {
        description:
            actions?.length && actionsModule
                ? createElement(
                      'div',
                      null,
                      body,
                      createElement(actionsModule.NotificationActions, {
                          actions,
                          panelPath,
                          onAction: () => toast.dismiss(id),
                      }),
                  )
                : (body ?? undefined),
        icon: icon && iconModule ? createElement(iconModule.Icon, { name: icon, className: 'size-4' }) : undefined,
        classNames: iconColor ? { icon: textColor(iconColor) } : undefined,
        duration: persistent ? Infinity : (duration ?? undefined),
        closeButton: persistent || undefined,
    });
}
