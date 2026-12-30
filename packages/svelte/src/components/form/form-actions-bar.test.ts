// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import FormActionsBar from '@/components/form/form-actions-bar.svelte';

afterEach(cleanup);

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        draw(() => part(FormActionsBar, { sticky: true }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeTruthy();
        cleanup();
        draw(() => part(FormActionsBar, { sticky: false }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
