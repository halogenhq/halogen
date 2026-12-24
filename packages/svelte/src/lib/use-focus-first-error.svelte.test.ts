// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { focusError, useFocusFirstError } from '@/lib/use-focus-first-error.svelte';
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

describe('focusError', () => {
    const field = (name: string, control: string) => `<div data-halogen-field="${name}">${control}</div>`;
    const invalid = (id: string, more = '') => `<input id="${id}" aria-invalid="true" ${more} />`;

    afterEach(() => void (document.body.innerHTML = ''));

    it('goes from one field with an error to the next, and from the last to the first', () => {
        document.body.innerHTML =
            field('title', invalid('title')) +
            field('email', '<input id="email" />') +
            field('hidden', invalid('hidden', 'disabled')) +
            field('level', invalid('open', 'type="radio"') + invalid('closed', 'type="radio"')) +
            field('body', invalid('body'));
        const visited = Array.from({ length: 4 }, () => {
            focusError(document.body, document.activeElement);
            return document.activeElement?.id;
        });
        expect(visited).toEqual(['title', 'open', 'body', 'title']);
        focusError(document.body, document.getElementById('email'));
        expect(document.activeElement?.id).toBe('open');
    });
});
