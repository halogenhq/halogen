import { keepSame, type KeptRecord } from '@halogenhq/core';
import type { Current } from '@/lib/use-snapshot.svelte';

// What `read` gives, which a response may bring as a new object that reads the same: what stays the same keeps the
// identity that it had, whole or value by value, so that a derived or an effect over it sees only what changed.
export function useKept<T extends KeptRecord>(read: () => T): Current<T> {
    let last: T | undefined;
    const kept = $derived.by(() => {
        const value = read();
        return (last = value && keepSame(last, value));
    });
    return {
        get current() {
            return kept;
        },
    };
}
