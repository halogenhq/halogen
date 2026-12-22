// The code of a part that `lazyExport` loads didn't arrive.
export class PartLoadError extends Error {
    override name = 'PartLoadError';
}

const failed = new Set<() => void>();

export function onRetry(reset: () => void) {
    failed.add(reset);
}

// React keeps the failure of a lazy component for good, so each that failed starts anew.
export function resetFailedParts() {
    for (const reset of failed) reset();
    failed.clear();
}
