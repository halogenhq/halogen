import { keepSame, type KeptRecord } from '@halogenhq/core';
import { useState } from 'react';

// `value`, which a response may bring as a new object that reads the same: what stays the same keeps the identity that it
// had, whole or value by value, so that a context, a `memo` or a hook's dependencies see only what changed.
export function useKept<T extends KeptRecord>(value: T): T {
    const [last, setLast] = useState({ value, kept: value });
    if (last.value === value) return last.kept;
    const kept = value && keepSame(last.kept, value);
    if (kept !== last.kept) setLast({ value, kept });
    return kept;
}
