// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, nextTick, provide, ref } from 'vue';
import { SidePanelDock, SidePanelProvider, useHeldSidePanel, useSidePanel } from '@/components/patterns/side-panel';
import { newPlace, SIDE_PANEL } from '@/components/patterns/side-panel/context';
import SidePanelContent from '@/components/patterns/side-panel/side-panel-content.vue';
import { SidebarProvider } from '@/components/ui/sidebar';
import { renderTemplate } from '@/test/render';

const Owner = defineComponent({
    props: { title: { type: String, required: true } },
    setup: (props) => ({
        ...useSidePanel(props.title.toLowerCase(), () => ({ title: props.title, isSheet: props.title === 'Notes' })),
        ...useHeldSidePanel(),
    }),
    template: `
        <button type="button" @click="open">Open {{ title }}</button>
        <Teleport v-if="target" :to="target">
            <button type="button" @click="hold">Save {{ title }}</button>
            <button type="button" @click="release">Saved {{ title }}</button>
        </Teleport>`,
});

async function draw(width: number, owners = ref(['Notes', 'Assistant'])) {
    window.innerWidth = width;
    const drawn = renderTemplate(
        `<SidebarProvider><SidePanelProvider><SidePanelDock>
            <Owner v-for="title in owners" :key="title" :title="title" />
        </SidePanelDock></SidePanelProvider></SidebarProvider>`,
        { SidebarProvider, SidePanelProvider, SidePanelDock, Owner },
        () => ({ owners }),
    );
    await nextTick();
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
            await nextTick();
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
            await nextTick();
            await waitFor(() => expect(inset()).toBe(room));
            expect(isWindowBottomCovered()).toBe(role === 'dialog');
            await fireEvent.click(button('Close'));
            await nextTick();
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
        const place = newPlace();
        place.opened.value = { id: 'notes', title: 'Notes' };
        const panels = ref(['sheet']);
        renderTemplate(
            '<section v-for="id in panels" :key="id" :id="id"><SidePanelContent :title-id="`${id}-title`" /></section>',
            { SidePanelContent },
            () => {
                provide(SIDE_PANEL, place);
                return { panels };
            },
        );
        await nextTick();
        expect(place.panel.value?.id).toBe('sheet');
        panels.value = ['sheet', 'dock'];
        await nextTick();
        expect(place.panel.value?.id).toBe('dock');
        panels.value = ['dock'];
        await nextTick();
        expect(place.panel.value?.id).toBe('dock');
        expect(place.target.value?.closest('section')?.id).toBe('dock');
    });

    it('closes with the page whose owner leaves', async () => {
        const owners = ref(['Notes', 'Assistant']);
        await draw(1440, owners);
        await fireEvent.click(button('Open Notes'));
        await screen.findByRole('region', { name: 'Notes' });
        owners.value = ['Assistant'];
        await nextTick();
        await nextTick();
        expect(screen.queryByRole('region')).toBeNull();
    });
});
