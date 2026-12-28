import { router } from '@inertiajs/core';
import { translator, type Translator } from './i18n';
import type { NotificationsPosition, Panel, SharedProps } from './contract.gen';

// The renderer's toaster loads with the first toast instead of with the shell, which keeps it out of the first page
// load: `requestToaster` tells the renderer to mount it, and the renderer keeps each toast until it has.
let requested = false;
const listeners = new Set<() => void>();

// The toaster renders beside the page rather than inside it, so it can't read the page's props: they follow the
// visits, for the panel's path, which tells an action's URL into the panel from any other, and the messages.
let props: Partial<SharedProps> = {};
let stopFollowing: (() => void) | undefined;

// The renderer follows the pages before its app, whose first page fires `navigate` too, and a second call returns the
// first one's stop.
/** @internal */
export function followPage(): () => void {
    if (stopFollowing) return stopFollowing;
    const off = router.on('navigate', ({ detail: { page } }) => {
        props = page.props as Partial<SharedProps>;
    });
    const stop = () => {
        off();
        stopFollowing = undefined;
    };
    stopFollowing = stop;
    return stop;
}

// A button that the renderer itself puts on a toast, such as Retry, which closes the toast as it runs unless the toast
// `staysOpen`.
export type ToastButton = { label: string; onClick: () => void; staysOpen?: boolean };

/** @internal */
export function requestToaster(): void {
    if (requested) return;
    requested = true;
    listeners.forEach((listener) => listener());
}

/** @internal */
export function subscribeToToasts(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** @internal */
export function hasToasts(): boolean {
    return requested;
}

/** @internal */
export function toastTranslator(): Translator {
    return translator(props);
}

// What renders beside the page, such as the dialog that confirms it's the user, reads its panel here.
/** @internal */
export function shownPanel(): Panel | undefined {
    return props.panel;
}

// A toast's actions resolve their URLs against the path of the panel shown.
/** @internal */
export function toastPanelPath(): string | undefined {
    return props.panel?.path;
}

// The writing direction orders `align`.
type ToastPlacement = { side: 'top' | 'bottom'; align: 'start' | 'center' | 'end' };

// On a phone, toasts drop from the top while a layer covers the window's bottom, whose controls they would hide.
/** @internal */
export function toastPlacement(
    position: NotificationsPosition = props.panel?.notificationsPosition ?? 'bottom-end',
    { phone = false, covered = isWindowBottomCovered() }: { phone?: boolean; covered?: boolean } = {},
) {
    const [side, align] = position.split('-') as [ToastPlacement['side'], ToastPlacement['align']];
    return { side: phone && covered ? 'top' : side, align } satisfies ToastPlacement;
}

// The open layers that reach the window's bottom on a phone: a sheet, a drawer or the sidebar over the page.
const bottomLayers = new Set<symbol>();
const bottomListeners = new Set<() => void>();

// A layer that opens over the window's bottom says so, and the function that it gets back says that it closed.
/** @internal */
export function coverWindowBottom(): () => void {
    const layer = Symbol('layer');
    bottomLayers.add(layer);
    bottomListeners.forEach((listener) => listener());
    return () => {
        if (bottomLayers.delete(layer)) bottomListeners.forEach((listener) => listener());
    };
}

/** @internal */
export function subscribeToWindowBottom(listener: () => void): () => void {
    bottomListeners.add(listener);
    return () => bottomListeners.delete(listener);
}

/** @internal */
export function isWindowBottomCovered(): boolean {
    return bottomLayers.size > 0;
}

const openRequests = new Set<() => void>();

// A host's component opens the drawer of the user's notifications as the bell does. A panel without database
// notifications has no drawer, and nothing opens.
export function openDatabaseNotifications(): void {
    openRequests.forEach((open) => open());
}

/** @internal */
export function subscribeToDatabaseNotificationsOpen(open: () => void): () => void {
    openRequests.add(open);
    return () => openRequests.delete(open);
}
