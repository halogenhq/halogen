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

// An owner with its own state, which the panel keeps as it draws the owner's content.
const Owner = defineComponent({
    props: { title: { type: String, required: true } },
    setup: (props) => ({
        ...useSidePanel(props.title.toLowerCase(), () => ({ title: props.title, isSheet: props.title === 'Notes' })),
        ...useHeldSidePanel(),
        count: ref(0),
    }),
    template: `
        <button type="button" @click="open">Open {{ title }}</button>
        <Teleport v-if="target" :to="target">
            <button type="button" @click="count++">{{ title }} counted {{ count }}</button>
            <button type="button" @click="hold">Save {{ title }}</button>
            <button type="button" @click="release">Saved {{ title }}</button>
        </Teleport>
        <Teleport v-if="tools" :to="tools"><button type="button" @click="count = 0">Reset {{ title }}</button></Teleport>`,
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
    it.each([
        ['docked beside the page', 1440, 'region'],
        ['over the page on a phone', 390, 'dialog'],
    ] as const)('shows one owner at a time %s, named by its heading, which takes the focus', async (_, width, role) => {
        await draw(width);
        button('Open Notes').focus();
        await fireEvent.click(button('Open Notes'));
        const panel = await screen.findByRole(role, { name: 'Notes' });
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Notes' })));

        await fireEvent.click(button('Notes counted 0'));
        expect(panel.textContent).toContain('Notes counted 1');

        await fireEvent.click(button('Open Assistant'));
        expect(await screen.findByRole(role, { name: 'Assistant' })).toBeTruthy();
        expect(screen.queryByText(/Notes counted/)).toBeNull();
        expect(await screen.findByText(/Assistant counted/)).toBeTruthy();
    });

    it.each([
        ['a phone, whose page it hides', 390, true],
        ['a tablet, whose page shows beside it', 800, false],
    ])('is modal on %s', async (_, width, modal) => {
        await draw(width);
        const opener = button('Open Notes');
        opener.focus();
        await fireEvent.click(opener);
        const panel = await screen.findByRole('dialog', { name: 'Notes' });
        expect(panel.getAttribute('aria-modal')).toBe(modal ? 'true' : null);
        await fireEvent.keyDown(panel, { key: 'Escape' });
        await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Notes' })).toBeNull());
        await waitFor(() => expect(document.activeElement).toBe(opener));
    });

    it('closes from its header, giving the focus back to what opened it', async () => {
        await draw(1440);
        const opener = button('Open Notes');
        opener.focus();
        await fireEvent.click(opener);
        await nextTick();
        // The owner's own buttons sit in the header, before Close.
        expect(button('Reset Notes').parentElement?.nextElementSibling).toBe(button('Close'));
        await fireEvent.click(button('Close'));
        expect(screen.queryByRole('region', { name: 'Notes' })).toBeNull();
        expect(document.activeElement).toBe(opener);
    });

    it('takes the width that the user drags or keys it to, which the browser keeps', async () => {
        const { unmount } = await draw(1440);
        await fireEvent.click(button('Open Notes'));
        const panel = await screen.findByRole('region', { name: 'Notes' });
        expect(panel.style.width).toBe('400px');
        const handle = await screen.findByRole('separator', { name: 'Resize the side panel' });
        expect(handle.getAttribute('aria-controls')).toBe(panel.id);
        handle.focus();
        await fireEvent.keyDown(handle, { key: 'ArrowLeft' });
        expect(panel.style.width).toBe('416px');
        unmount();

        await draw(1440);
        await fireEvent.click(button('Open Notes'));
        expect((await screen.findByRole('region', { name: 'Notes' })).style.width).toBe('416px');
    });

    it('closes over the page as a link visits a page or a write lands on another, and stays docked beside it', async () => {
        const visit = (options: object = {}) => ({
            visit: {
                method: 'get',
                url: new URL('/admin/comments', window.location.href),
                only: [],
                except: [],
                reset: [],
                async: false,
                prefetch: false,
                component: null,
                ...options,
            },
        });
        const fire = async (type: 'before' | 'navigate', detail: object) => {
            document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail, cancelable: true }));
            await nextTick();
        };
        const open = async (role: 'dialog' | 'region') => {
            await fireEvent.click(button('Open Notes'));
            return screen.findByRole(role, { name: 'Notes' });
        };
        const landed = { page: {}, type: 'visit' };

        const { unmount } = await draw(390);
        await open('dialog');
        await fire('before', visit({ async: true }));
        await fire('before', visit({ prefetch: true }));
        await fire('before', visit({ method: 'post' }));
        expect(screen.getByRole('dialog', { name: 'Notes' })).toBeTruthy();
        await fire('before', visit());
        expect(screen.queryByRole('dialog')).toBeNull();
        await open('dialog');
        await fire('navigate', landed);
        expect(screen.queryByRole('dialog')).toBeNull();

        await open('dialog');
        await fireEvent.click(button('Save Notes'));
        await fire('navigate', landed);
        await fireEvent.click(button('Saved Notes'));
        expect(screen.getByRole('dialog', { name: 'Notes' }), "the panel's own write keeps it").toBeTruthy();
        await fire('navigate', landed);
        expect(screen.queryByRole('dialog')).toBeNull();
        unmount();

        await draw(1440);
        await open('region');
        await fire('before', visit());
        await fire('navigate', landed);
        expect(screen.getByRole('region', { name: 'Notes' })).toBeTruthy();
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
        expect(sheet.previousElementSibling?.className).toContain('bg-black/10');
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
