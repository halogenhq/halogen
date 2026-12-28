import type { Action, Notification, Status } from './contract.gen';
import type { ToastButton } from './toast';
import { UNDO_ACTION, forgetUndo, undoUrl } from './undo';

// Another button than the notification's own actions, the ID of the toast that this one takes the place of, the background
// run whose progress it shows, and what runs once the user closes it.
/** @internal */
export type ToastNotification = Notification & {
    id?: string;
    button?: ToastButton;
    run?: string;
    onClose?: () => void;
};

// The toaster's type of each status. It announces an `error` at once.
const TYPES = { success: 'success', warning: 'warning', danger: 'error', info: 'info' } as const satisfies Record<
    Status,
    string
>;

// What a renderer's toaster takes for a notification, besides what it draws. A danger toast without a duration stays until
// the user closes it, as a persistent one does, and one that repeats its words takes the place of the first. A toast that
// offers to undo a run forgets the undo on the server once it closes without the user picking Undo, which `onAction` of
// its actions tells. A run's toast stays until the run's end takes its place.
/** @internal */
export function toastOptions(notification: ToastNotification) {
    const { id, status, title, body, bodyHtml, duration, actions, button, run, onClose } = notification;
    const undo = undoUrl({ actions });
    const isDanger = status === 'danger';
    let undone = false;
    return {
        id: id ?? (isDanger ? JSON.stringify([title, body, bodyHtml]) : undefined),
        type: run === undefined ? TYPES[status] : ('loading' as const),
        title,
        duration: duration === 'persistent' ? Infinity : (duration ?? (isDanger ? Infinity : undefined)),
        action: button && {
            label: button.label,
            onAction: button.onClick,
            dismiss: button.staysOpen ? false : undefined,
        },
        // A run's action closes its toast before it tells which action it is, so the check waits for the click to end.
        onDismiss: undo
            ? (_details?: { reason: string }) =>
                  queueMicrotask(() => {
                      if (!undone) void forgetUndo(undo);
                  })
            : onClose &&
              ((details?: { reason: string }) => {
                  if (details?.reason !== 'imperative') onClose();
              }),
        onAction: (action: Action, _event: unknown, run?: () => void) => {
            if (action.name === UNDO_ACTION) undone = true;
            run?.();
        },
    };
}
