import { keepSame, type KeptRecord } from '@halogenhq/core';
import { computed, type ComputedRef } from 'vue';

// What `read` gives, which a response may bring as a new object that reads the same: what stays the same keeps the
// identity that it had, whole or value by value, so that a computed or a watcher over it sees only what changed.
export function useKept<T extends KeptRecord>(read: () => T): ComputedRef<T> {
    return computed((previous?: T) => {
        const value = read();
        return value && keepSame(previous, value);
    });
}
