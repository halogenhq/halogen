import { useState } from 'react';

// A place in one part of the page that another part renders into, through a portal. Its element comes and goes with the
// part that holds it, and draws only what follows it with `useSnapshot`.
export type Slot = {
    ref: (element: HTMLElement | null) => void;
    subscribe: (listener: () => void) => () => void;
    getSnapshot: () => HTMLElement | null;
};

function createSlot(): Slot {
    const listeners = new Set<() => void>();
    let shown: HTMLElement | null = null;
    return {
        ref: (element) => {
            shown = element;
            listeners.forEach((listener) => listener());
        },
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => shown,
    };
}

export function useSlot(): Slot {
    const [slot] = useState(createSlot);
    return slot;
}
