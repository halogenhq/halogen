// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { ToggleField } from '@/components/fields/toggle';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('ToggleField', () => {
    it('shows the value and writes a boolean, with its label beside it', () => {
        const component = { ...base, onIcon: 'eye' as const, offIcon: 'eye-off' as const, onColor: 'success' as const };
        const { onChange } = controlled(false, (props) => <ToggleField component={component} {...props} />);
        const toggle = screen.getByRole('switch');
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        expect(toggle.classList).toContain('color-gray');
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('horizontal');
        fireEvent.click(toggle);
        expect(onChange).toHaveBeenLastCalledWith(true);
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        expect(toggle.className).toContain('data-checked:bg-(--tone)');
        // Each colour binds the one tone that the track reads, so a switch takes the colour of its state alone.
        expect(toggle.classList).toContain('color-success');
        expect(toggle.classList).not.toContain('color-gray');
        expect(document.querySelector('[data-slot="toggle-icon"]')?.className).toContain('end-1');
    });

    it('puts its label above the switch when it is not inline', () => {
        const component = { ...base, inline: false };
        controlled(true, (props) => <ToggleField component={component} {...props} />);
        const toggle = screen.getByRole('switch');
        expect(toggle.closest('[data-orientation]')?.getAttribute('data-orientation')).toBe('vertical');
        expect(document.querySelector('[data-slot="toggle-icon"]')).toBeNull();
    });

    it('is required when it must be accepted', () => {
        controlled(false, (props) => <ToggleField component={{ ...base, accepted: true }} {...props} />);
        expect(screen.getByRole('switch').getAttribute('aria-required')).toBe('true');
    });
});
