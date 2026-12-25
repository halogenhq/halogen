// @vitest-environment jsdom
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import BareColorPickerField from '@/components/fields/color-picker.svelte';
import { base, controlled, framed } from '@/test/fields';

const ColorPickerField = framed(BareColorPickerField);

afterEach(cleanup);

describe('ColorPickerField', () => {
    it('writes the typed color, and null when a nullable column is cleared by its button', async () => {
        const component = { ...base, nullable: true };
        const { onChange } = controlled('#FFF', (props) => part(ColorPickerField, { component, ...props }));
        const input = screen.getByRole('textbox', { name: 'Title' });
        await fireEvent.input(input, '#f59e0b');
        expect(onChange).toHaveBeenLastCalledWith('#f59e0b');
        await fireEvent.click(screen.getByRole('button', { name: 'Clear the color' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(input).toHaveProperty('value', '');
        expect(screen.queryByRole('button', { name: 'Clear the color' })).toBeNull();
    });

    it('draws its area and sliders from the gradients that UI SDK sets', async () => {
        controlled('#2563eb', (props) => part(ColorPickerField, { component: { ...base, alpha: true }, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Pick a color' }));
        const classes = async (part: string) => {
            await waitFor(() => expect(document.querySelector(part)).not.toBeNull());
            return [...document.querySelectorAll(part)].map((element) => element.className.split(' '));
        };
        // `bg-(--x)` would set the background's colour, which a gradient isn't.
        expect(await classes('[data-slot="color-picker-area"]')).toEqual([
            expect.arrayContaining(['bg-(image:--color-area-background)']),
        ]);
        const [hue, transparency] = await classes('[data-slot="color-picker-slider"]');
        expect(hue).toContain('bg-(image:--color-slider-background)');
        expect(transparency).toContain('alpha-track');
    });

    it('opens its picker against the whole field rather than the swatch inside it', async () => {
        controlled('#2563eb', (props) => part(ColorPickerField, { component: base, ...props }));
        const rect = (left: number, top: number, width: number, height: number) => () =>
            DOMRect.fromRect({ x: left, y: top, width, height });
        document.querySelector<HTMLElement>('[data-slot="input-group"]')!.getBoundingClientRect = rect(
            100,
            50,
            300,
            32,
        );
        const trigger = screen.getByRole('button', { name: 'Pick a color' });
        trigger.getBoundingClientRect = rect(108, 54, 24, 24);
        await fireEvent.click(trigger);
        const popup = await screen.findByRole('dialog');
        await waitFor(() => expect(popup.style.getPropertyValue('--anchor-width')).toBe('300px'));
    });

    it("picks one of its swatches in the field's format", async () => {
        const component = { ...base, format: 'rgb' as const, swatches: ['#2563eb', '#16a34a'] };
        const { onChange } = controlled('', (props) => part(ColorPickerField, { component, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Pick a color' }));
        const swatches = await screen.findByRole('listbox', { name: 'Suggested colors' });
        await fireEvent.click(swatches.querySelectorAll('[role="option"]')[1]);
        expect(onChange).toHaveBeenLastCalledWith('rgb(22 163 74)');
    });
});
