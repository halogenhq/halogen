// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup } from '@/test/draw';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { ToggleField } from '@/components/fields/toggle';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('ToggleField', () => {
    it('shows the value and writes a boolean, with its label beside it', async () => {
        const component = { ...base, onIcon: 'eye' as const, offIcon: 'eye-off' as const, onColor: 'success' as const };
        const { onChange } = controlled(false, (props) => h(ToggleField, { component, ...props }));
        const toggle = screen.getByRole('switch');
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        // The state without a colour of its own keeps the registry's track.
        expect(toggle.className).not.toMatch(/\bcolor-/);
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('horizontal');
        await fireEvent.click(toggle);
        expect(onChange).toHaveBeenLastCalledWith(true);
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        expect(toggle.className).toContain('data-checked:bg-(--tone)');
        expect(toggle.classList).toContain('color-success');
        expect(document.querySelector('[data-slot="toggle-icon"]')?.className).toContain(
            'start-[calc(--spacing(6)-1px)]',
        );
    });

    it('puts its label above the switch when it is not inline', () => {
        const component = { ...base, inline: false };
        controlled(true, (props) => h(ToggleField, { component, ...props }));
        const toggle = screen.getByRole('switch');
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('vertical');
        expect(document.querySelector('[data-slot="toggle-icon"]')).toBeNull();
    });

    it('is required when it must be accepted', () => {
        controlled(false, (props) => h(ToggleField, { component: { ...base, accepted: true }, ...props }));
        expect(screen.getByRole('switch').getAttribute('aria-required')).toBe('true');
    });
});
