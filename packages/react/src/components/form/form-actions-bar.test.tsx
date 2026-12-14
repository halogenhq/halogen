// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { FormActionsBar, type AutosaveStatus } from '@/components/form/form-actions-bar';

beforeAll(() => {
    const page = { props: { panel: { locale: 'en' }, translations } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(cleanup);

function bar(isDirty: boolean, autosave: AutosaveStatus | null = null, sticky = true) {
    render(
        <FormActionsBar sticky={sticky} isDirty={isDirty} autosave={autosave}>
            <button type="submit">Save changes</button>
        </FormActionsBar>,
    );
    return screen.getByRole('status');
}

describe('FormActionsBar', () => {
    it('says nothing of a form that the user has not changed', () => {
        expect(bar(false).textContent).toBe('');
    });

    it('says that a changed form is unsaved', () => {
        expect(bar(true).textContent).toBe('Unsaved changes');
    });

    it('says where the autosave is, and that a failed one left the changes unsaved', () => {
        expect(bar(true, 'saving').textContent).toBe('Saving…');
        cleanup();
        expect(bar(false, 'saved').textContent).toBe('Saved');
        cleanup();
        expect(bar(true, 'saved').textContent).toBe('Unsaved changes');
        cleanup();
        expect(bar(true, 'failed').textContent).toBe('Not saved');
    });

    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        const row = bar(false).parentElement!;
        expect(row.className.split(' ')).toContain('sticky-action-bar-row');
        expect(row.parentElement!.hasAttribute('data-sticky-action-bar')).toBe(true);
        expect(row.parentElement!.className.split(' ')).toContain('sticky-action-bar');
        cleanup();
        expect(bar(false, null, false).closest('[data-sticky-action-bar]')).toBeNull();
    });
});
