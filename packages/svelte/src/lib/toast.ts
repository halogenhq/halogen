import {
    UNDO_ACTION,
    keepIconNodes,
    requestToaster,
    toastOptions,
    toastPanelPath,
    type Color,
    type Status,
    type ToastNotification,
} from '@halogenhq/core';
import { createRawSnippet, type Component, type ComponentProps } from 'svelte';
import type Icon from '@/components/icon.svelte';
import type NotificationActions from '@/components/notification-actions.svelte';

// A component that loads with the first toast that has it, and its props.
type Drawn<C extends Component<any>> = { Component: C; props: ComponentProps<C> };

// What a toast carries for the `Toaster` besides its title and body.
export type ToastData = {
    status: Status;
    // The notification's own icon, instead of the status's.
    icon?: Drawn<typeof Icon>;
    iconColor?: Color;
    // The color that tints the toast's background.
    color?: Color;
    actions?: Drawn<typeof NotificationActions>;
    // The background run whose progress it shows.
    run?: string;
    // The ID that the server's log has of the request that failed.
    requestId?: string;
};

// Loads the code of the toasts ahead of the first one, as the panel's layout does once it has painted, so that a toast
// still shows after the network is gone, such as the one of a visit that it failed.
export function preloadToasts(): void {
    void import('@/components/toaster.svelte');
}

const htmlOf = (html: string) => createRawSnippet(() => ({ render: () => `<div class="rich-content">${html}</div>` }));

// Shows a toast in the panel's `Toaster`: its icon in its color, its body, as text or as the HTML that the server
// rendered from Markdown and sanitized, its actions, for its duration, tinted in its color, with the renderer's own
// `button` beside them. A persistent toast stays until the user closes it, as a danger one without a duration does.
// Picking a link or the button closes it, and so does a run of a record action that says so (`close`). A toast that
// offers to undo a run forgets the undo on the server once it closes without the user picking Undo.
//
// A host's component shows its own toasts with it, such as `toast({ status: 'success', title: 'Rescheduled' })`. One
// with the `id` of a toast that still shows takes its place, and so does a danger one that repeats its words.
export async function toast(notification: ToastNotification): Promise<void> {
    const { status, body, bodyHtml, icon, iconColor, color, actions, iconNodes, run, requestId } = notification;
    keepIconNodes({ iconNodes });
    requestToaster();
    const [{ toaster }, parts] = await Promise.all([
        import('@/components/toaster.svelte'),
        icon || actions?.length
            ? Promise.all([import('@/components/icon.svelte'), import('@/components/notification-actions.svelte')])
            : null,
    ]);
    const [iconModule, actionsModule] = parts ?? [];
    const { onAction, ...options } = toastOptions(notification);
    const data: ToastData = {
        status,
        run,
        requestId,
        icon: icon && iconModule ? { Component: iconModule.default, props: { name: icon } } : undefined,
        iconColor: iconColor ?? undefined,
        color: color ?? undefined,
        actions:
            actions?.length && actionsModule
                ? {
                      Component: actionsModule.default,
                      props: {
                          actions,
                          panelPath: toastPanelPath(),
                          onAction,
                          // Its toast closed with the press, and the server keeps an undo that it rolled back.
                          onFailure: (action) => {
                              if (action.name === UNDO_ACTION) void toast(notification);
                          },
                          onClose: () => toaster.dismiss(id),
                      },
                  }
                : undefined,
    };
    const id: string = toaster({
        ...options,
        description: bodyHtml ? htmlOf(bodyHtml) : (body ?? undefined),
        data,
    });
}

export async function dismissToast(id: string): Promise<void> {
    const { toaster } = await import('@/components/toaster.svelte');
    toaster.dismiss(id);
}
