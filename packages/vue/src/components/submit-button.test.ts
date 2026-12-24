// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import SubmitButton from '@/components/submit-button.vue';

afterEach(cleanup);

describe('SubmitButton', () => {
    it('submits its form, and is neither busy nor disabled while it waits for nothing', async () => {
        await render(() => h(SubmitButton, null, () => 'Save'));
        const button = screen.getByRole('button', { name: 'Save' });
        expect(button.getAttribute('type')).toBe('submit');
        expect(button.hasAttribute('aria-busy')).toBe(false);
        expect(button.querySelector('svg')).toBeNull();
    });

    it('stays focusable and named while pending, with a spinner over its unseen label', async () => {
        await render(() => h(SubmitButton, { pending: true }, () => 'Save'));
        const button = screen.getByRole('button', { name: 'Save' });
        expect(button.getAttribute('aria-busy')).toBe('true');
        expect(button.getAttribute('aria-disabled')).toBe('true');
        expect(button.hasAttribute('disabled')).toBe(false);
        expect(button.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
        expect(screen.getByText('Save').className).toContain('opacity-0');
    });
});
