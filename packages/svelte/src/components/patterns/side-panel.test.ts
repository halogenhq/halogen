// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import { setContext, tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Place, SIDE_PANEL } from '@/components/patterns/side-panel/context.svelte';
import SidePanelContent from '@/components/patterns/side-panel/side-panel-content.svelte';
import { act, box, render as renderNode } from '@/test/draw.svelte';
import { component, part } from '@/test/parts';
import { render } from '@/test/render';
import SidePanel from '@/test/side-panel.svelte';

async function draw(width: number, owners = ['Notes', 'Assistant']) {
    window.innerWidth = width;
    const drawn = render(SidePanel, { owners });
    await tick();
    return drawn;
}

const button = (name: string) => screen.getByRole('button', { name, hidden: true });

beforeEach(() => localStorage.clear());
afterEach(() => {
    window.innerWidth = 1024;
    vi.restoreAllMocks();
});

describe('the side panel', () => {
    it('stays over the page as its own write lands on another, and closes as any other does', async () => {
        const land = async () => {
            document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: {}, type: 'visit' } }));
            await tick();
        };
        await draw(390);
        await fireEvent.click(button('Open Notes'));
        await screen.findByRole('dialog', { name: 'Notes' });
        await fireEvent.click(button('Save Notes'));
        await land();
        await fireEvent.click(button('Saved Notes'));
        expect(screen.getByRole('dialog', { name: 'Notes' })).toBeTruthy();
        await land();
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it("gives the toasts the room that it takes at the window's end, and on a phone sends them to the top", async () => {
        const root = document.documentElement;
        const inset = () => root.style.getPropertyValue('--side-panel-inset');
        vi.spyOn(root, 'clientWidth', 'get').mockReturnValue(1440);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({ left: 984, right: 1432 } as DOMRect);
        for (const [width, role, room] of [
            [1440, 'region', '456px'],
            [768, 'dialog', '456px'],
            [390, 'dialog', ''],
        ] as const) {
            const { unmount } = await draw(width);
            await fireEvent.click(button('Open Notes'));
            await screen.findByRole(role, { name: 'Notes' });
            await tick();
            await waitFor(() => expect(inset()).toBe(room));
            expect(isWindowBottomCovered()).toBe(role === 'dialog');
            await fireEvent.click(button('Close'));
            await tick();
            expect(inset()).toBe('');
            expect(isWindowBottomCovered()).toBe(false);
            unmount();
        }
    });

    it("lies over a tablet's page beside it, and on a phone fills the window or comes up over a backdrop", async () => {
        const tablet = await draw(768);
        await fireEvent.click(button('Open Notes'));
        const beside = await screen.findByRole('dialog', { name: 'Notes' });
        expect(beside.style.getPropertyValue('--side-panel-width')).toBe('400px');
        // UI SDK's dialog measures what the keyboard covers, which would hide the composer at the sheet's foot.
        expect(beside.className).toContain('bottom-(--keyboard-inset)');
        expect(document.querySelector('[data-slot="dialog-backdrop"]')).toBeNull();
        tablet.unmount();

        await draw(390);
        await fireEvent.click(button('Open Notes'));
        const sheet = await screen.findByRole('dialog', { name: 'Notes' });
        expect(sheet.dataset.side).toBe('bottom');
        expect(sheet.className).toContain('data-[side=bottom]:bottom-(--keyboard-inset)');
        await fireEvent.click(button('Open Assistant'));
        expect((await screen.findByRole('dialog', { name: 'Assistant' })).dataset.side).toBeUndefined();
    });

    it('gives the place to the panel that mounts last while another one leaves', async () => {
        const place = new Place();
        place.opened = { id: 'notes', title: 'Notes' };
        const panels = box(['sheet']);
        const Panels = component(() => {
            setContext(SIDE_PANEL, place);
            return () =>
                ['sheet', 'dock'].map((id) =>
                    panels.current.includes(id)
                        ? part('section', { id }, part(SidePanelContent, { titleId: id }))
                        : null,
                );
        });
        await renderNode(() => part(Panels));
        expect(place.panel?.id).toBe('sheet');
        await act(() => (panels.current = ['sheet', 'dock']));
        expect(place.panel?.id).toBe('dock');
        await act(() => (panels.current = ['dock']));
        expect(place.panel?.id).toBe('dock');
    });

    it('closes with the page whose owner leaves', async () => {
        const { rerender } = await draw(1440);
        await fireEvent.click(button('Open Notes'));
        await screen.findByRole('region', { name: 'Notes' });
        await rerender({ owners: ['Assistant'] });
        expect(screen.queryByRole('region')).toBeNull();
    });
});
