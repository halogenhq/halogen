import { router, type Page } from '@inertiajs/core';
import { translator, type Translator } from './i18n';
import type { NotificationsPosition, SharedProps } from './schema.gen';

// The renderer's toaster loads with the first toast instead of with the shell, which keeps it out of the first page
// load: `requestToaster` tells the renderer to mount it, and the renderer keeps each toast until it has.
let requested = false;
const listeners = new Set<() => void>();

// The toaster renders beside the page rather than inside it, so it can't read the page's props: they follow the
// visits, for the panel's path, which tells an action's URL into the panel from any other, and the messages.
let props: Partial<SharedProps> = {};
router.on('navigate', ({ detail: { page } }: { detail: { page: Page<SharedProps> } }) => {
    props = page.props;
});

/** A button that the renderer itself puts on a toast, such as Retry, which runs `onClick` and closes the toast. */
export type ToastButton = { label: string; onClick: () => void };

/** Asks the renderer to mount its toaster, as the first toast does. */
export function requestToaster(): void {
    if (requested) return;
    requested = true;
    listeners.forEach((listener) => listener());
}

/** Calls `listener` once a toast asks for the toaster, until the returned function unsubscribes it. */
export function subscribeToToasts(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Whether a toast has been shown, so the renderer's toaster should be mounted. */
export function hasToasts(): boolean {
    return requested;
}

/** The messages of the page shown, for the toaster. */
export function toastTranslator(): Translator {
    return translator(props);
}

/** The path of the panel shown, which a toast's actions resolve their URLs against. */
export function toastPanelPath(): string | undefined {
    return props.panel?.path;
}

/** The edge of the page that the toasts show on, and where along it, which the writing direction orders. */
export type ToastPlacement = { side: 'top' | 'bottom'; align: 'start' | 'center' | 'end' };

/** Where the panel shown puts its toasts (`Panel::notifications_position`), the bottom end unless it says. */
export function toastPlacement(position: NotificationsPosition = props.panel?.notificationsPosition ?? 'bottom-end') {
    const [side, align] = position.split('-') as [ToastPlacement['side'], ToastPlacement['align']];
    return { side, align } satisfies ToastPlacement;
}

const openRequests = new Set<() => void>();

/**
 * Opens the drawer of the user's notifications, as the bell does, such as from a host's component that tells the user
 * something waits there. A panel without database notifications has no drawer, and nothing opens.
 */
export function openDatabaseNotifications(): void {
    openRequests.forEach((open) => open());
}

/** Calls `open` whenever `openDatabaseNotifications()` runs, until the returned function unsubscribes it. */
export function subscribeToDatabaseNotificationsOpen(open: () => void): () => void {
    openRequests.add(open);
    return () => openRequests.delete(open);
}
