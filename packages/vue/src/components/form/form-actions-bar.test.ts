// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import FormActionsBar from '@/components/form/form-actions-bar.vue';

afterEach(cleanup);

describe('FormActionsBar', () => {
    it('is the sticky action bar, under which the toasts rise, unless the resource opts out (B19)', () => {
        draw(() => h(FormActionsBar, { sticky: true }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeTruthy();
        cleanup();
        draw(() => h(FormActionsBar, { sticky: false }, () => ['Save']));
        expect(screen.getByText('Save').closest('[data-sticky-action-bar]')).toBeNull();
    });
});
