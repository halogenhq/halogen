import type { Page } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { createElement, type ReactNode } from 'react';
import { translator, type Translator } from '@/lib/i18n';
import type { Color, Notification, SharedData, Status } from '@/types';

/** What a toast carries for the `Toaster` besides its title and body. */
export type ToastData = {
    status: Status;
    /** The notification's own icon, instead of the status's. */
    icon?: ReactNode;
    iconColor?: Color;
    actions?: ReactNode;
};

/** UI SDK's type of each status, which a danger toast's `error` has announced assertively. */
const TYPES = { success: 'success', warning: 'warning', danger: 'error', info: 'info' } as const;

// The toaster's queue and the `Toaster` load on the first toast instead of with the shell chunk, which keeps them out
// of the first page load. The queue keeps a toast until the `Toaster` mounts and shows it.
let requested = false;
const listeners = new Set<() => void>();

// The `Toaster` renders beside the page rather than inside it, so it can't read the page's props: they follow the
// visits, for the panel's path, which tells an action's URL into the panel from any other, and the messages.
let props: Partial<SharedData> = {};
router.on('navigate', ({ detail: { page } }: { detail: { page: Page<SharedData> } }) => {
    props = page.props;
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

/** The messages of the page shown, for the `Toaster`. */
export function toastTranslator(): Translator {
    return translator(props);
}

/**
 * Loads the code of the toasts ahead of the first one, as the panel's layout does once it has painted, so that a toast
 * still shows after the network is gone, such as the one of a visit that it failed.
 */
export function preloadToasts(): void {
    void import('@/components/toaster');
}

/** A button that the renderer itself puts on a toast, such as Retry, which runs `onClick` and closes the toast. */
export type ToastButton = { label: string; onClick: () => void };

/**
 * Shows a toast in the panel's `Toaster`: its icon in its color, its body and its actions, for its duration, with the
 * renderer's own `button` beside them. A persistent toast stays until the user closes it, and picking an action or the
 * button closes it.
 */
export async function toast({
    status,
    title,
    body,
    icon,
    iconColor,
    duration,
    actions,
    button,
}: Notification & { button?: ToastButton }): Promise<void> {
    if (!requested) {
        requested = true;
        listeners.forEach((listener) => listener());
    }
    const [{ toaster }, parts] = await Promise.all([
        import('@/components/toaster'),
        icon || actions?.length
            ? Promise.all([import('@/components/icon'), import('@/components/notification-actions')])
            : null,
    ]);
    const [iconModule, actionsModule] = parts ?? [];
    const data: ToastData = {
        status,
        icon: icon && iconModule ? createElement(iconModule.Icon, { name: icon }) : undefined,
        iconColor: iconColor ?? undefined,
        actions:
            actions?.length && actionsModule
                ? createElement(actionsModule.NotificationActions, {
                      actions,
                      panelPath: props.panel?.path,
                      onAction: () => toaster.dismiss(id),
                  })
                : undefined,
    };
    const id: string = toaster({
        type: TYPES[status],
        title,
        description: body ?? undefined,
        duration: duration === 'persistent' ? Infinity : (duration ?? undefined),
        action: button && { label: button.label, onAction: button.onClick },
        data,
    });
}
