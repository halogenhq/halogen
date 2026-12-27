import { beforeEach, expect, it, vi } from 'vitest';
import type { Action } from './contract.gen';
import { toastOptions } from './toast-options';
import { forgetUndo } from './undo';

vi.mock('./undo', async (original) => ({ ...(await original<object>()), forgetUndo: vi.fn() }));

const undo = { name: 'undo', label: 'Undo', runUrl: '/admin/comments/undo/01J' } as Action;
const settled = () => new Promise<void>((resolve) => queueMicrotask(resolve));

beforeEach(() => vi.mocked(forgetUndo).mockReset());

it('keeps a danger toast until the user closes it, and one that has no duration for the usual time', () => {
    expect(toastOptions({ status: 'danger', title: 'Failed' }).duration).toBe(Infinity);
    expect(toastOptions({ status: 'danger', title: 'Failed', duration: 4000 }).duration).toBe(4000);
    expect(toastOptions({ status: 'info', title: 'Queued', duration: 'persistent' }).duration).toBe(Infinity);
    expect(toastOptions({ status: 'success', title: 'Saved' }).duration).toBeUndefined();
});

it('gives danger toasts of the same words one ID, and any toast its own', () => {
    const failed = { status: 'danger', title: 'Failed', body: 'Try again.' } as const;
    expect(toastOptions(failed).id).toBe(toastOptions({ ...failed }).id);
    expect(toastOptions(failed).id).not.toBe(toastOptions({ ...failed, body: undefined }).id);
    expect(toastOptions({ ...failed, id: 'network' }).id).toBe('network');
    expect(toastOptions({ status: 'success', title: 'Saved' }).id).toBeUndefined();
});

it('announces a danger toast as an error, and offers its own button', () => {
    const onClick = vi.fn();
    const { type, action } = toastOptions({
        status: 'danger',
        title: 'Offline',
        button: { label: 'Try again', onClick },
    });
    expect(type).toBe('error');
    expect(action).toEqual({ label: 'Try again', onAction: onClick });
});

it('forgets an undo that the user leaves, and not the one that they pick', async () => {
    const left = toastOptions({ status: 'success', title: 'Deleted', actions: [undo] });
    left.onAction({ ...undo, name: 'view' }, undefined);
    left.onDismiss!();
    await settled();
    expect(forgetUndo).toHaveBeenCalledExactlyOnceWith(undo.runUrl);

    const picked = toastOptions({ status: 'success', title: 'Deleted', actions: [undo] });
    const run = vi.fn();
    // The toast closes before its action says which one it is.
    picked.onDismiss!();
    picked.onAction(undo, undefined, run);
    await settled();
    expect(run).toHaveBeenCalledOnce();
    expect(forgetUndo).toHaveBeenCalledOnce();
});

it('has nothing to forget without an undo', () => {
    expect(toastOptions({ status: 'success', title: 'Saved' }).onDismiss).toBeUndefined();
});

it("keeps a run's toast open, whose own button leaves it there, and tells when the user closes it", () => {
    const onClose = vi.fn();
    const { type, action, onDismiss } = toastOptions({
        status: 'info',
        title: 'Back up now',
        run: 'a',
        button: { label: 'Cancel', onClick: vi.fn(), staysOpen: true },
        onClose,
    });
    expect(type).toBe('loading');
    expect(action?.dismiss).toBe(false);
    onDismiss?.({ reason: 'imperative' });
    expect(onClose).not.toHaveBeenCalled();
    onDismiss?.({ reason: 'close-press' });
    expect(onClose).toHaveBeenCalledOnce();
});
