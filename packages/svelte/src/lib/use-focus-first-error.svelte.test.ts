// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { useFocusFirstError } from '@/lib/use-focus-first-error.svelte';
import { run } from '@/test/render';

function form() {
    const state = $state({ processing: false, errors: {} as Record<string, string> });
    document.body.innerHTML = ['Title', 'Hidden', 'Slug', 'Body']
        .map((label) => `<input aria-label="${label}" ${label === 'Hidden' ? 'disabled' : ''} />`)
        .join('');
    run(() =>
        useFocusFirstError(
            () => document.body,
            () => state.processing,
            () => Object.keys(state.errors).length > 0,
        ),
    );
    return async (processing: boolean, errors: Record<string, string> = {}) => {
        for (const field of document.querySelectorAll('input')) {
            field.setAttribute('aria-invalid', String(field.getAttribute('aria-label')!.toLowerCase() in errors));
        }
        Object.assign(state, { processing, errors });
        await tick();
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
