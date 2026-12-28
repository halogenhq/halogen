// The code of a part that loads on its own didn't arrive.
/** @internal */
export class PartLoadError extends Error {
    override name = 'PartLoadError';
}

const failed = new Set<() => void>();

/** @internal */
export function onRetry(reset: () => void): void {
    failed.add(reset);
}

// A renderer may keep the failure of a lazy component for good, so each that failed starts anew.
/** @internal */
export function resetFailedParts(): void {
    for (const reset of failed) reset();
    failed.clear();
}

const LEAVING_MS = 10_000;

let leftAt = -Infinity;

if (typeof window !== 'undefined') {
    window.addEventListener('beforeunload', () => (leftAt = performance.now()));
    window.addEventListener('pageshow', () => (leftAt = -Infinity));
}

// Loads a part's code. WebKit cancels the imports of a page that the user leaves, which shows until the next one
// answers, and those that start after the user left too. Such a part didn't fail, so it keeps waiting. A page that
// stays after all, as a download's does, tells of the failure late.
/** @internal */
export async function loadShown<M>(load: () => Promise<M>): Promise<M> {
    try {
        return await load();
    } catch (error) {
        const wait = leftAt + LEAVING_MS - performance.now();
        if (wait > 0) await new Promise((resolve) => setTimeout(resolve, wait));
        throw error;
    }
}
