// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { act, cleanup, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useRememberedDraft } from '@/hooks/use-remembered-draft';

const remember = vi.fn();

beforeEach(() => {
    vi.useFakeTimers();
    vi.spyOn(router, 'remember').mockImplementation(remember);
    vi.spyOn(router, 'restore').mockReturnValue('Cut');
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.restoreAllMocks();
    remember.mockReset();
});

function type(result: { current: ReturnType<typeof useRememberedDraft> }, text: string) {
    for (const letter of text) act(() => result.current[1]((draft) => draft + letter));
}

describe('useRememberedDraft', () => {
    it('starts from the kept text and writes the history once the user pauses', () => {
        const { result } = renderHook(() => useRememberedDraft('draft'));
        expect(result.current[0]).toBe('Cut');
        type(result, ' the intro?');
        expect(remember).not.toHaveBeenCalled();
        act(() => vi.advanceTimersByTime(500));
        expect(remember).toHaveBeenCalledExactlyOnceWith('Cut the intro?', 'draft');
    });

    it('writes what is left as its box closes', () => {
        const { result, unmount } = renderHook(() => useRememberedDraft('draft'));
        type(result, '!');
        unmount();
        expect(remember).toHaveBeenCalledExactlyOnceWith('Cut!', 'draft');
    });
});
