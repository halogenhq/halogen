export function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function sameJson(a: unknown, b: unknown): boolean {
    return a === b || JSON.stringify(a) === JSON.stringify(b);
}

// By identity, so that a list picked anew from the same values counts as the same one.
export function sameItems(a: readonly unknown[], b: readonly unknown[]): boolean {
    return a.length === b.length && a.every((item, index) => Object.is(item, b[index]));
}

// Only the values whose identity differs are compared as JSON, whatever the order of the names.
export function sameValues(a: Record<string, unknown>, b: Record<string, unknown>): boolean {
    return Object.keys({ ...a, ...b }).every((name) => sameJson(a[name], b[name]));
}

// `previous` when `next` reads the same, and otherwise `next` with the values that stayed the same taken from
// `previous`, so that what compares by identity sees only what changed.
export function keepSame<T extends object>(previous: T | undefined, next: T): T {
    if (!previous) return next;
    const keys = Object.keys(next) as (keyof T)[];
    const kept = { ...next };
    let isSame = keys.length === Object.keys(previous).length;
    for (const key of keys) {
        if (Object.hasOwn(previous, key) && sameJson(previous[key], next[key])) kept[key] = previous[key];
        else isSame = false;
    }
    return isSame ? previous : kept;
}
