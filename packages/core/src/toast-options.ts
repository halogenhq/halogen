import type { Action, Notification, Status } from './contract.gen';
import type { ToastButton } from './toast';
import { UNDO_ACTION, forgetUndo, undoUrl } from './undo';

// Another button than the notification's own actions, and the ID of the toast that this one takes the place of.
export type ToastNotification = Notification & { id?: string; button?: ToastButton };

// The toaster's type of each status. It announces an `error` at once.
const TYPES = { success: 'success', warning: 'warning', danger: 'error', info: 'info' } as const satisfies Record<
    Status,
    string
>;

// What a renderer's toaster takes for a notification, besides what it draws. A danger toast without a duration stays until
// the user closes it, as a persistent one does, and one that repeats its words takes the place of the first. A toast that
// offers to undo a run forgets the undo on the server once it closes without the user picking Undo, which `onAction` of
// its actions tells.
export function toastOptions({ id, status, title, body, bodyHtml, duration, actions, button }: ToastNotification) {
    const undo = undoUrl({ actions });
    const isDanger = status === 'danger';
    let undone = false;
    return {
        id: id ?? (isDanger ? JSON.stringify([title, body, bodyHtml]) : undefined),
        type: TYPES[status],
        title,
        duration: duration === 'persistent' ? Infinity : (duration ?? (isDanger ? Infinity : undefined)),
        action: button && { label: button.label, onAction: button.onClick },
        // A run's action closes its toast before it tells which action it is, so the check waits for the click to end.
        onDismiss: undo
            ? () =>
                  queueMicrotask(() => {
                      if (!undone) void forgetUndo(undo);
                  })
            : undefined,
        onAction: (action: Action, _event: unknown, run?: () => void) => {
            if (action.name === UNDO_ACTION) undone = true;
            run?.();
        },
    };
}
