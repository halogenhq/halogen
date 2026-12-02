import type { Notification } from '@/types';

// Sonner and its `Toaster` load on the first toast instead of with the shell chunk, which keeps them out of the first
// page load. Sonner replays the toasts it already holds to a `Toaster` that subscribes later, so none is lost.
let requested = false;
const listeners = new Set<() => void>();

/** Subscribes to the first toast, for `useSyncExternalStore`. */
export function subscribeToToasts(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Whether a toast has been shown, so the `Toaster` should be mounted. */
export function hasToasts(): boolean {
    return requested;
}

/** Shows a toast in the panel's `Toaster`. */
export async function toast({ status, title, body }: Notification): Promise<void> {
    if (!requested) {
        requested = true;
        listeners.forEach((listener) => listener());
    }
    const { toast } = await import('sonner');
    const show = { success: toast.success, warning: toast.warning, danger: toast.error, info: toast.info }[status];
    show(title, { description: body ?? undefined });
}
