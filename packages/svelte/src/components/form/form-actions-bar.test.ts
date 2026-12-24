// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent, textOf } from '@/test/events';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import type { ComponentProps } from 'svelte';
import { part } from '@/test/parts';
import FormActionsBar from '@/components/form/form-actions-bar.svelte';
import FormStatus from '@/components/form/form-status.svelte';
import { english } from '@/test/catalog';

beforeAll(() => {
    const page = { props: { panel: { locale: 'en', catalogUrl: english } } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(cleanup);

type Status = ComponentProps<typeof FormStatus>;

const still = { saving: false, failure: null, errors: 0, isDirty: false, saved: false, onRetry: () => {} };

function status(form: Partial<Status>) {
    cleanup();
    draw(() => part(FormStatus, { ...still, ...form }));
    return textOf(screen.getByRole('status'));
}

describe('FormStatus', () => {
    it('shows the first that holds of saving, the errors with the unsaved changes, and the autosave', () => {
        const all = { errors: 2, isDirty: true, saved: true };
        expect(status({ ...all, saving: true, failure: 'offline' })).toBe('Saving…');
        expect(screen.queryByRole('alert'), 'a save in flight has not failed').toBeNull();
        expect(status(all)).toBe('2 errors Unsaved changes');
        expect(status({ ...all, isDirty: false })).toBe('2 errors');
        expect(status({ ...all, errors: 0 })).toBe('Unsaved changes');
        expect(status({ saved: true })).toBe('Saved');
        expect(status({})).toBe('');
    });

    it.each([
        ['offline', "Not saved, you're offline"],
        ['unreachable', "Not saved, the server couldn't be reached"],
        ['refused', 'Not saved'],
    ] as const)('says in one alert that a save failed, and offers to retry it (%s)', async (failure, text) => {
        const onRetry = vi.fn();
        expect(status({ failure, errors: 1, isDirty: true, onRetry })).toBe('');
        expect(textOf(screen.getByRole('alert'))).toBe(`${text} Try again`);
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(onRetry).toHaveBeenCalledOnce();
    });

    it('goes to the next field with an error', async () => {
        const onNextError = vi.fn();
        status({ errors: 1, onNextError });
        await fireEvent.click(screen.getByRole('button', { name: '1 error' }));
        expect(onNextError).toHaveBeenCalledOnce();
    });
});

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        draw(() => part(FormActionsBar, { sticky: true }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeTruthy();
        cleanup();
        draw(() => part(FormActionsBar, { sticky: false }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
