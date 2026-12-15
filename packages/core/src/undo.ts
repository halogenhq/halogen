import type { Notification } from './contract.gen';
import { requestJson } from './writes';

/** The name of the action under the toast of an undoable run that undoes it (`ActionDefinition::undoable`). */
export const UNDO_ACTION = 'undo';

/** The URL of the undo that `notification` offers under its body, if it offers one. */
export function undoUrl(notification: Pick<Notification, 'actions'>): string | undefined {
    return notification.actions?.find((action) => action.name === UNDO_ACTION)?.runUrl ?? undefined;
}

/**
 * Forgets the undo at `url` on the server, for a toast that closed without the user picking its Undo, so that nothing
 * undoes a run once no toast offers to. A background request, which waits for the writes in flight; the undo expires
 * on its own when the request fails.
 */
export async function forgetUndo(url: string): Promise<void> {
    await requestJson<undefined>({ method: 'delete', url }, { background: true }).catch(() => undefined);
}
