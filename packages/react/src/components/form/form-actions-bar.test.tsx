// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { FormActionsBar, FormStatus } from '@/components/form/form-actions-bar';
import { english } from '@/test/catalog';

beforeAll(() => {
    const page = { props: { panel: { locale: 'en', catalogUrl: english } } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(cleanup);

type Status = Parameters<typeof FormStatus>[0];

const still: Status = { saving: false, failure: null, errors: 0, isDirty: false, saved: false, onRetry: () => {} };

function status(form: Partial<Status>) {
    cleanup();
    render(<FormStatus {...still} {...form} />);
    return screen.getByRole('status').textContent;
}

describe('FormStatus', () => {
    it('shows the first that holds of saving, the errors, the unsaved changes and the autosave', () => {
        const all = { errors: 2, isDirty: true, saved: true };
        expect(status({ ...all, saving: true, failure: 'offline' })).toBe('Saving…');
        expect(screen.queryByRole('alert'), 'a save in flight has not failed').toBeNull();
        expect(status(all)).toBe('2 errors');
        expect(status({ ...all, errors: 0 })).toBe('Unsaved changes');
        expect(status({ saved: true })).toBe('Saved');
        expect(status({})).toBe('');
    });

    it.each([
        ['offline', "Not saved, you're offline"],
        ['unreachable', "Not saved, the server couldn't be reached"],
        ['refused', 'Not saved'],
    ] as const)('says in one alert that a save failed, and offers to retry it (%s)', (failure, text) => {
        const onRetry = vi.fn();
        expect(status({ failure, errors: 1, isDirty: true, onRetry })).toBe('');
        expect(screen.getByRole('alert').textContent).toBe(`${text}Try again`);
        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(onRetry).toHaveBeenCalledOnce();
    });

    it('goes to the next field with an error', () => {
        const onNextError = vi.fn();
        status({ errors: 1, onNextError });
        fireEvent.click(screen.getByRole('button', { name: '1 error' }));
        expect(onNextError).toHaveBeenCalledOnce();
    });
});

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        render(<FormActionsBar sticky>Save</FormActionsBar>);
        const sticky = screen.getByText('Save');
        expect(sticky.hasAttribute('data-sticky-action-bar')).toBe(true);
        expect(sticky.className.split(' ')).toContain('sticky-action-bar');
        cleanup();
        render(<FormActionsBar sticky={false}>Save</FormActionsBar>);
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
