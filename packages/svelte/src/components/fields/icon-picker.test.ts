// @vitest-environment jsdom
import { http } from '@inertiajs/core';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent, textOf } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import BareIconPickerField from '@/components/fields/icon-picker.svelte';
import { base, controlled, framed } from '@/test/fields';

const IconPickerField = framed(BareIconPickerField);

const node = [['path', { d: 'M0 0' }]];
const request = vi.fn();

function answer(icons: string[], total = icons.length) {
    return {
        status: 200,
        headers: {},
        data: JSON.stringify({
            icons,
            iconNodes: Object.fromEntries(icons.map((icon) => [icon, node])),
            total,
        }),
    };
}

beforeEach(() => {
    request.mockReset().mockResolvedValue(answer(['anvil', 'bell', 'graduation-cap']));
    vi.spyOn(http, 'getClient').mockReturnValue({ request });
});
afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const draw = (value: string | null, extra = {}) =>
    controlled(
        value,
        (props) =>
            part(IconPickerField, {
                component: { ...base, nullable: true },
                ...props,
                optionsUrl: '/admin/posts/create',
                path: 'sections.icon',
            }),
        extra,
    );

describe('IconPickerField', () => {
    it('writes the name of the icon that the user picks, and closes', async () => {
        const { onChange } = draw(null);
        const trigger = screen.getByRole('button', { name: 'Title' });
        expect(textOf(trigger)).toBe('Pick an icon');
        await fireEvent.click(trigger);
        const cell = await screen.findByRole('gridcell', { name: 'Graduation cap' });
        expect(request.mock.calls[0][0]).toMatchObject({
            url: '/admin/posts/create/fields/sections.icon/options',
            params: { page: 1 },
        });
        await fireEvent.click(cell);
        expect(onChange).toHaveBeenLastCalledWith('graduation-cap');
        expect(textOf(trigger)).toBe('Graduation cap');
        await waitFor(() => expect(trigger.getAttribute('aria-expanded')).toBe('false'));
    });

    it('marks the icon that the field holds, and clears it', async () => {
        const { onChange } = draw('bell');
        await fireEvent.click(screen.getByRole('button', { name: 'Title' }));
        const cell = await screen.findByRole('gridcell', { name: 'Bell' });
        expect(cell.getAttribute('aria-selected')).toBe('true');
        await fireEvent.click(screen.getByRole('button', { name: 'Clear the icon', hidden: true }));
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('searches as the user types, and the down arrow goes to the first icon found', async () => {
        draw(null);
        await fireEvent.click(screen.getByRole('button', { name: 'Title' }));
        await screen.findByRole('gridcell', { name: 'Anvil' });
        request.mockResolvedValue(answer(['cat', 'cable-car']));
        const search = screen.getByRole('searchbox', { name: 'Search icons…' });
        await fireEvent.input(search, 'ca');
        const cat = await screen.findByRole('gridcell', { name: 'Cat' });
        expect(request.mock.lastCall![0]).toMatchObject({ params: { search: 'ca', page: 1 } });
        expect(screen.queryByRole('gridcell', { name: 'Anvil' })).toBeNull();
        await fireEvent.keyDown(search, { key: 'ArrowDown' });
        expect(document.activeElement).toBe(cat);
        request.mockResolvedValue(answer([]));
        await fireEvent.input(search, 'zzz');
        expect(await screen.findByText('No icons found')).toBeTruthy();
    });

    it('loads the next page as its last rows show', async () => {
        request.mockResolvedValueOnce(answer(['anvil', 'bell'], 3)).mockResolvedValueOnce(answer(['cat'], 3));
        draw(null);
        await fireEvent.click(screen.getByRole('button', { name: 'Title' }));
        expect(await screen.findByRole('gridcell', { name: 'Cat' })).toBeTruthy();
        expect(screen.getAllByRole('gridcell')).toHaveLength(3);
        expect(request.mock.lastCall![0]).toMatchObject({ params: { page: 2 } });
        expect(request).toHaveBeenCalledTimes(2);
    });

    it('says that the icons failed to load', async () => {
        request.mockRejectedValue(new Error('offline'));
        draw(null);
        await fireEvent.click(screen.getByRole('button', { name: 'Title' }));
        expect((await screen.findByRole('alert')).textContent).toBe("Couldn't load the icons. Try again.");
    });

    it('opens nothing while it is disabled', () => {
        draw('bell', { disabled: true });
        expect(screen.getByRole<HTMLButtonElement>('button', { name: 'Title' }).disabled).toBe(true);
        expect(screen.queryByRole('button', { name: 'Clear the icon' })).toBeNull();
    });
});
