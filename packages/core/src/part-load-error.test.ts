// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { loadShown, onRetry, resetFailedParts } from './part-load-error';

afterEach(() => {
    window.dispatchEvent(new Event('pageshow'));
    vi.useRealTimers();
});

it('starts each failed part anew, once', () => {
    const reset = vi.fn();
    onRetry(reset);
    resetFailedParts();
    resetFailedParts();
    expect(reset).toHaveBeenCalledTimes(1);
});

const cancelled = () => Promise.reject(new TypeError('Importing a module script failed.'));

it('tells of a failure at once on a page that stays', async () => {
    await expect(loadShown(cancelled)).rejects.toThrow('Importing');
});

it('keeps a part waiting whose load starts after the user left the page', async () => {
    vi.useFakeTimers();
    window.dispatchEvent(new Event('beforeunload'));
    await vi.advanceTimersByTimeAsync(1_000);
    const failed = vi.fn();
    void loadShown(cancelled).catch(failed);
    await vi.advanceTimersByTimeAsync(8_000);
    expect(failed).not.toHaveBeenCalled();

    // A download leaves the page where it is.
    await vi.advanceTimersByTimeAsync(1_000);
    expect(failed).toHaveBeenCalledTimes(1);
});
