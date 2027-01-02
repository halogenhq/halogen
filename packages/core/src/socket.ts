import type { Page } from '@inertiajs/core';

// Whether the panel's socket is lost, as `realtime` tells. The page counts on it until then, and from then on asks for what
// it brought at intervals.
let isLost = false;
const listeners = new Set<() => void>();

export const isSocketLost = () => isLost;

export function setSocketLost(lost: boolean): void {
    if (lost === isLost) return;
    isLost = lost;
    for (const listener of listeners) listener();
}

export function subscribeToSocket(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

// Follows the code that opens the socket, which is as good as lost where that code doesn't load.
/** @internal */
export function followOpening(opening: Promise<unknown>): void {
    void opening.catch((error: unknown) => {
        setSocketLost(true);
        throw error;
    });
}

// Whether the socket, while it is open, reloads one of `props` as it changes.
/** @internal */
export const hasLiveProp = ({ liveProps = {} }: Pick<Page, 'liveProps'>, props: readonly string[]) =>
    props.some((prop) => prop in liveProps);
