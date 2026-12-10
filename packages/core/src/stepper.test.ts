// @vitest-environment jsdom
import { checkDirection, checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { stepper } from './stepper';

const markup = `<root>
    <step value="compose">Compose</step>
    <step value="schedule">Schedule</step>
    <step value="review" disabled>Review</step>
</root>`;

const tabbable = (view: { part: (slot: 'step', key: string) => HTMLElement | undefined }) =>
    ['compose', 'schedule', 'review'].filter((key) => view.part('step', key)!.getAttribute('tabindex') === '0');

describe('stepper', () => {
    it('is one tab stop, on the open step, which the arrows move along', async () => {
        const view = mount(stepper, { value: 'schedule' }, markup);
        try {
            expect(tabbable(view)).toEqual(['schedule']);
            expect(view.part('step', 'schedule')!.getAttribute('aria-current')).toBe('step');
            expect(view.part('step', 'compose')!.hasAttribute('aria-current')).toBe(false);
            await view.keys('Tab');
            expect(document.activeElement).toBe(view.part('step', 'schedule'));
            await view.keys('ArrowLeft');
            expect(document.activeElement).toBe(view.part('step', 'compose'));
            await view.keys('End');
            expect(document.activeElement).toBe(view.part('step', 'review'));
            expect(tabbable(view)).toEqual(['review']);
        } finally {
            view.unmount();
        }
    });

    it('opens a step it may open on Enter or a click', async () => {
        const onValueChange = vi.fn();
        const view = mount(stepper, { value: 'schedule', onValueChange }, markup);
        try {
            view.part('step', 'schedule')!.focus();
            await view.keys('ArrowLeft', 'Enter');
            expect(onValueChange).toHaveBeenCalledExactlyOnceWith(
                'compose',
                expect.objectContaining({ reason: 'item-press' }),
            );
            await view.click(view.part('step', 'compose')!);
            expect(onValueChange).toHaveBeenCalledTimes(2);
            await view.click(view.part('step', 'schedule')!);
            expect(onValueChange, 'the open step is open already').toHaveBeenCalledTimes(2);
        } finally {
            view.unmount();
        }
    });

    it('keeps the focus on a step it can not open yet, which says so and opens nothing', async () => {
        const onValueChange = vi.fn();
        const view = mount(stepper, { value: 'schedule', onValueChange }, markup);
        try {
            const review = view.part('step', 'review')!;
            expect(review.getAttribute('aria-disabled')).toBe('true');
            expect(review.hasAttribute('disabled')).toBe(false);
            expect(view.part('step', 'compose')!.hasAttribute('aria-disabled')).toBe(false);
            view.part('step', 'schedule')!.focus();
            await view.keys('ArrowRight', 'Space', 'Enter');
            expect(document.activeElement).toBe(review);
            await view.click(review);
            expect(onValueChange).not.toHaveBeenCalled();
        } finally {
            view.unmount();
        }
    });

    it('renders buttons with one tab stop on the server, and moves by the reading direction', async () => {
        const html = checkServer(stepper, { value: 'compose' }, markup);
        expect(html).toContain('type="button"');
        expect(html.match(/tabindex="0"/g)).toHaveLength(1);
        await checkDirection(stepper, { value: 'compose' }, markup);
    });
});
