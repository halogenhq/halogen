// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import SliderField from '@/components/fields/slider.svelte';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('SliderField', () => {
    const slider = { ...base, label: 'Rating', minValue: 0, maxValue: 10, step: 2 };

    it('shows the value and writes the next step', async () => {
        const { onChange } = controlled(4, (props) => part(SliderField, { component: slider, ...props }));
        const thumb = screen.getByRole('slider', { name: 'Rating' });
        expect(thumb).toHaveProperty('value', '4');
        expect(screen.getByText('4')).toBeTruthy();
        await fireEvent.keyDown(thumb, { key: 'ArrowRight' });
        expect(onChange).toHaveBeenLastCalledWith(6);
    });

    it("starts an empty value at the minimum and names each end of a range's thumbs", async () => {
        const { onChange } = controlled(null, (props) =>
            part(SliderField, { component: { ...slider, range: true }, ...props }),
        );
        const low = screen.getByRole('slider', { name: 'Low end of Rating' });
        const high = screen.getByRole('slider', { name: 'High end of Rating' });
        expect([low, high].map((thumb) => (thumb as HTMLInputElement).value)).toEqual(['0', '10']);
        await fireEvent.keyDown(high, { key: 'ArrowLeft' });
        expect(onChange).toHaveBeenLastCalledWith([0, 8]);
    });
});
