// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import FormActionsBar from '@/components/form/form-actions-bar.vue';
import FormStatus from '@/components/form/form-status.vue';
import { english } from '@/test/catalog';

beforeAll(() => {
    const page = { props: { panel: { locale: 'en', catalogUrl: english } } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(cleanup);

type Status = InstanceType<typeof FormStatus>['$props'];

const still = { saving: false, failure: null, errors: 0, isDirty: false, saved: false, onRetry: () => {} };

function status(form: Partial<Status>) {
    cleanup();
    draw(() => h(FormStatus, { ...still, ...form }));
    return screen.getByRole('status').textContent;
}

describe('FormStatus', () => {
    it('shows the first that holds of saving, the errors with the unsaved changes, and the autosave', () => {
        const all = { errors: 2, isDirty: true, saved: true };
        expect(status({ ...all, saving: true, failure: 'offline' })).toBe('Saving…');
        expect(screen.queryByRole('alert'), 'a save in flight has not failed').toBeNull();
        expect(status(all)).toBe('2 errorsUnsaved changes');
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
        expect(screen.getByRole('alert').textContent).toBe(`${text}Try again`);
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(onRetry).toHaveBeenCalledOnce();
    });

    it('goes to the next field with an error', async () => {
        const onNextError = vi.fn();
        status({ errors: 1, findsErrors: true, onNextError });
        await fireEvent.click(screen.getByRole('button', { name: '1 error' }));
        expect(onNextError).toHaveBeenCalledOnce();
    });
});

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        draw(() => h(FormActionsBar, { sticky: true }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeTruthy();
        cleanup();
        draw(() => h(FormActionsBar, { sticky: false }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
