// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { reportFailure } from './report-failure';

const caught = vi.fn((event: ErrorEvent) => event.preventDefault());

afterEach(() => {
    window.removeEventListener('error', caught);
    caught.mockClear();
});

it("reaches the window's error event once for each error", () => {
    window.addEventListener('error', caught);
    const error = new Error('no reading');
    reportFailure(error);
    reportFailure(error);
    expect(caught.mock.calls.map(([event]) => event.error as unknown)).toEqual([error]);
    reportFailure('offline');
    reportFailure('offline');
    expect(caught).toHaveBeenCalledTimes(3);
});
