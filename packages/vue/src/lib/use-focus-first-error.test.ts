// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { describe, expect, it, vi } from 'vitest';
import { h, nextTick, reactive, ref } from 'vue';
import { useFocusFirstError } from '@/lib/use-focus-first-error';
import { render } from '@/test/render';

function form() {
    const state = reactive({ processing: false, errors: {} as Record<string, string> });
    const field = (label: string, disabled = false) =>
        h('input', { 'aria-label': label, 'aria-invalid': !!state.errors[label.toLowerCase()], disabled });
    render(() => {
        const root = ref<HTMLElement | null>(null);
        useFocusFirstError(
            root,
            () => state.processing,
            () => Object.keys(state.errors).length > 0,
        );
        return () => h('div', { ref: root }, [field('Title'), field('Hidden', true), field('Slug'), field('Body')]);
    });
    return async (processing: boolean, errors: Record<string, string> = {}) => {
        Object.assign(state, { processing, errors });
        await nextTick();
    };
}

describe('useFocusFirstError', () => {
    it('focuses the first invalid control that takes the focus once a submit fails', async () => {
        const update = form();
        await update(true);
        await update(false, { hidden: 'Bad.', body: 'Bad.', slug: 'Bad.' });
        await vi.waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Slug')));
    });

    it('leaves the focus alone without a submit, or after one that succeeds', async () => {
        const update = form();
        await update(false, { title: 'Bad.' });
        expect(document.activeElement).toBe(document.body);
        await update(true);
        await update(false);
        await update(false, { title: 'Bad.' });
        await Promise.resolve();
        expect(document.activeElement).toBe(document.body);
    });
});
