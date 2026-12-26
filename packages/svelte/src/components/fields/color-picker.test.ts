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
});
