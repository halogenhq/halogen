// The code of a part that loads on its own didn't arrive.
export class PartLoadError extends Error {
    override name = 'PartLoadError';
}

const failed = new Set<() => void>();

export function onRetry(reset: () => void): void {
    failed.add(reset);
}

// A renderer may keep the failure of a lazy component for good, so each that failed starts anew.
export function resetFailedParts(): void {
    for (const reset of failed) reset();
    failed.clear();
}
