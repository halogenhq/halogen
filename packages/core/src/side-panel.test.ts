// @vitest-environment jsdom
import { checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { sidePanelHandle } from './side-panel';

const markup = '<root aria-label="Resize the panel"></root>';

describe('the side panel handle', () => {
    it('is a separator that says its width and its bounds', () => {
        const view = mount(sidePanelHandle, { width: 448, min: 320, max: 768 }, markup);
        try {
            const handle = view.part('root')!;
            expect(handle.getAttribute('role')).toBe('separator');
            expect(handle.getAttribute('aria-orientation')).toBe('vertical');
            expect([handle.getAttribute('aria-valuenow'), handle.getAttribute('aria-valuemin')]).toEqual([
                '448',
                '320',
            ]);
            expect(handle.getAttribute('aria-valuemax')).toBe('768');
        } finally {
            view.unmount();
        }
    });

    it('widens the panel toward the page with the arrows, by more with Shift, to its bounds with Home and End', async () => {
        const onWidthChange = vi.fn();
        const onWidthCommit = vi.fn();
        const view = mount(sidePanelHandle, { defaultWidth: 448, onWidthChange, onWidthCommit }, markup);
        try {
            view.part('root')!.focus();
            await view.keys('ArrowLeft');
            expect(onWidthChange).toHaveBeenLastCalledWith(464, expect.objectContaining({ reason: 'handle-key' }));
            await view.keys('Shift+ArrowRight');
            expect(onWidthChange).toHaveBeenLastCalledWith(400, expect.anything());
            await view.keys('End');
            expect(onWidthChange).toHaveBeenLastCalledWith(768, expect.anything());
            await view.keys('Home');
            expect(onWidthChange).toHaveBeenLastCalledWith(320, expect.anything());
            expect(onWidthCommit).toHaveBeenLastCalledWith(320);
        } finally {
            view.unmount();
        }
    });

    it('keeps the width that a key asks for, before the renderer passes a controlled width back', async () => {
        const onWidthCommit = vi.fn();
        const view = mount(sidePanelHandle, { width: 448, onWidthCommit }, markup);
        try {
            view.part('root')!.focus();
            await view.keys('ArrowLeft');
            expect(onWidthCommit).toHaveBeenLastCalledWith(464);
        } finally {
            view.unmount();
        }
    });

    it('widens it with the other arrow in a right-to-left page', async () => {
        const onWidthChange = vi.fn();
        document.documentElement.dir = 'rtl';
        const view = mount(sidePanelHandle, { defaultWidth: 448, onWidthChange }, markup);
        try {
            view.part('root')!.focus();
            await view.keys('ArrowRight');
            expect(onWidthChange).toHaveBeenLastCalledWith(464, expect.anything());
        } finally {
            view.unmount();
            document.documentElement.dir = '';
        }
    });

    it('renders on the server', () => {
        checkServer(sidePanelHandle, { width: 448 }, markup);
    });
});
