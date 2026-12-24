import { expect, it, vi } from 'vitest';
import { onRetry, resetFailedParts } from './part-load-error';

it('starts each failed part anew, once', () => {
    const reset = vi.fn();
    onRetry(reset);
    resetFailedParts();
    resetFailedParts();
    expect(reset).toHaveBeenCalledTimes(1);
});
