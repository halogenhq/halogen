// @vitest-environment jsdom
import { router } from '@inertiajs/vue3';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { nextTick, type Ref } from 'vue';
import { useRememberedDraft } from '@/lib/use-remembered-draft';
import { render } from '@/test/render';

const remember = vi.fn();

beforeEach(() => {
    vi.useFakeTimers();
    vi.spyOn(router, 'remember').mockImplementation(remember);
    vi.spyOn(router, 'restore').mockReturnValue('Cut');
});

afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    remember.mockReset();
});

function draftOf() {
    let draft!: Ref<string>;
    const { unmount } = render(() => {
        draft = useRememberedDraft('draft');
        return () => null;
    });
    const type = async (text: string) => {
        for (const letter of text) {
            draft.value += letter;
            await nextTick();
        }
    };
    return { draft, type, unmount };
}

describe('useRememberedDraft', () => {
    it('starts from the kept text and writes the history once the user pauses', async () => {
        const { draft, type } = draftOf();
        expect(draft.value).toBe('Cut');
        await type(' the intro?');
        expect(remember).not.toHaveBeenCalled();
        vi.advanceTimersByTime(500);
        expect(remember).toHaveBeenCalledExactlyOnceWith('Cut the intro?', 'draft');
    });

    it('writes what is left as its box closes', async () => {
        const { type, unmount } = draftOf();
        await type('!');
        unmount();
        expect(remember).toHaveBeenCalledExactlyOnceWith('Cut!', 'draft');
    });
});
