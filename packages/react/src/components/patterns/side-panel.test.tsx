// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SidePanelDock, SidePanelProvider, useHeldSidePanel, useSidePanel } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

function Owner({ id, title }: { id: string; title: string }) {
    const side = useSidePanel(id, { title, isSheet: title === 'Notes' });
    const { hold, release } = useHeldSidePanel();
    return (
        <>
            <button type="button" onClick={side.open}>
                Open {title}
            </button>
            {side.portal(
                <>
                    <button type="button" onClick={hold}>
                        Save {title}
                    </button>
                    <button type="button" onClick={release}>
                        Saved {title}
                    </button>
                </>,
            )}
        </>
    );
}

function renderPage(width: number, owners = ['Notes', 'Assistant']) {
    window.innerWidth = width;
    return render(
        <SidebarProvider>
            <SidePanelProvider>
                <SidePanelDock>
                    {owners.map((title) => (
                        <Owner key={title} id={title.toLowerCase()} title={title} />
                    ))}
                </SidePanelDock>
            </SidePanelProvider>
        </SidebarProvider>,
    );
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts/1/edit',
        component: 'Halogen/Resources/Edit',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english }, auth: { user: { id: 1 } } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    window.innerWidth = 1024;
});

describe('the side panel', () => {
    it('stays over the page as its own write lands on another, and closes as any other does', async () => {
        const land = () =>
            act(() => {
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: {}, type: 'visit' } }));
            });
        renderPage(390);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        await screen.findByRole('dialog', { name: 'Notes' });
        fireEvent.click(screen.getByRole('button', { name: 'Save Notes' }));
        land();
        fireEvent.click(screen.getByRole('button', { name: 'Saved Notes' }));
        expect(screen.getByRole('dialog', { name: 'Notes' })).toBeTruthy();
        land();
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it("gives the toasts the room that it takes at the window's end, and on a phone sends them to the top", async () => {
        const root = document.documentElement;
        const inset = () => root.style.getPropertyValue('--side-panel-inset');
        vi.spyOn(root, 'clientWidth', 'get').mockReturnValue(1440);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({ left: 984, right: 1432 } as DOMRect);
        for (const [width, role] of [
            [1440, 'region'],
            [768, 'dialog'],
        ] as const) {
            renderPage(width);
            fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
            await screen.findByRole(role, { name: 'Notes' });
            expect(inset()).toBe('456px');
            expect(isWindowBottomCovered()).toBe(role === 'dialog');
            fireEvent.click(screen.getByRole('button', { name: 'Close' }));
            expect(inset()).toBe('');
            cleanup();
        }

        renderPage(390);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        await screen.findByRole('dialog', { name: 'Notes' });
        expect(inset()).toBe('');
        expect(isWindowBottomCovered()).toBe(true);
        fireEvent.click(screen.getByRole('button', { name: 'Close' }));
        expect(isWindowBottomCovered()).toBe(false);
        vi.restoreAllMocks();
    });

    it("lies over a tablet's page as a sheet of the panel's width, beside the page, down to the on-screen keyboard", async () => {
        localStorage.clear();
        renderPage(768);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        const sheet = await screen.findByRole('dialog', { name: 'Notes' });
        expect(sheet.style.getPropertyValue('--side-panel-width')).toBe('400px');
        // UI SDK's dialog measures what the keyboard covers, which would hide the composer at the sheet's foot.
        expect(sheet.className).toContain('bottom-(--keyboard-inset)');
        expect(screen.getByRole('button', { name: 'Open Assistant' })).toBeTruthy();
        expect(document.querySelector('[data-slot="dialog-backdrop"]')).toBeNull();
    });

    it('comes up from the bottom of a phone over a backdrop, down to the on-screen keyboard', async () => {
        renderPage(390);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        const sheet = await screen.findByRole('dialog', { name: 'Notes' });
        expect(sheet.dataset.side).toBe('bottom');
        expect(sheet.className).toContain('data-[side=bottom]:bottom-(--keyboard-inset)');
    });

    it('fills a phone for an owner that asks for no sheet', async () => {
        renderPage(390);
        fireEvent.click(screen.getByRole('button', { name: 'Open Assistant' }));
        expect((await screen.findByRole('dialog', { name: 'Assistant' })).dataset.side).toBeUndefined();
    });

    it('closes with the page whose owner leaves', async () => {
        const { rerender } = renderPage(1440);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        await screen.findByRole('region', { name: 'Notes' });
        act(() =>
            rerender(
                <SidebarProvider>
                    <SidePanelProvider>
                        <SidePanelDock>
                            <Owner id="assistant" title="Assistant" />
                        </SidePanelDock>
                    </SidePanelProvider>
                </SidebarProvider>,
            ),
        );
        expect(screen.queryByRole('region')).toBeNull();
    });
});
