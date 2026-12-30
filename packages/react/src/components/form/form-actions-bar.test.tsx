// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormActionsBar } from '@/components/form/form-actions-bar';

afterEach(cleanup);

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        render(<FormActionsBar sticky>Save</FormActionsBar>);
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeTruthy();
        cleanup();
        render(<FormActionsBar sticky={false}>Save</FormActionsBar>);
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
