import { useEffect, useState } from 'react';

const listeners = new Set<(message: string) => void>();

/**
 * Has screen readers read `message` politely, once they finish what they are reading, without moving the focus:
 * for a change the user didn't move to, such as the page a visit lands on, the records that a table's search, filter,
 * tab or page brings, an optimistic update rolled back, or an undo or restore that succeeded. Toasts announce
 * themselves.
 */
export function announce(message: string) {
    for (const listener of listeners) listener(message);
}

/** The polite live region that `announce` writes to. The layout renders one, before anything is announced. */
export function LiveRegion() {
    const [message, setMessage] = useState('');

    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined;
        const listener = (next: string) => {
            // Emptied first, so that the same message twice is a change that is read again. The delay lets a focus
            // move that comes with the message be read first.
            setMessage('');
            clearTimeout(timer);
            timer = setTimeout(() => setMessage(next), 150);
        };
        listeners.add(listener);
        return () => {
            listeners.delete(listener);
            clearTimeout(timer);
        };
    }, []);

    return (
        <div data-slot="live-region" role="status" aria-live="polite" aria-atomic="true" className="sr-only">
            {message}
        </div>
    );
}
