// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import type { PendingVisit } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SidePanelDock, SidePanelProvider, useHeldSidePanel, useSidePanel } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

// An owner with its own state, which the panel keeps as it draws the owner's content.
function Owner({ id, title }: { id: string; title: string }) {
    const side = useSidePanel(id, { title, isSheet: title === 'Notes' });
    const { hold, release } = useHeldSidePanel();
    const [count, setCount] = useState(0);
    return (
        <>
            <button type="button" onClick={side.open}>
                Open {title}
            </button>
            {side.portal(
                <>
                    <button type="button" onClick={() => setCount(count + 1)}>
                        {title} counted {count}
                    </button>
                    <button type="button" onClick={hold}>
                        Save {title}
                    </button>
                    <button type="button" onClick={release}>
                        Saved {title}
                    </button>
                </>,
            )}
            {side.tools(
                <button type="button" onClick={() => setCount(0)}>
                    Reset {title}
                </button>,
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
    it.each([
        ['docked beside the page', 1440, 'region'],
        ['over the page on a phone', 390, 'dialog'],
    ] as const)('shows one owner at a time %s, named by its heading, which takes the focus', async (_, width, role) => {
        renderPage(width);
        const opener = screen.getByRole('button', { name: 'Open Notes' });
        opener.focus();
        fireEvent.click(opener);
        const panel = await screen.findByRole(role, { name: 'Notes' });
        expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Notes' }));

        fireEvent.click(screen.getByRole('button', { name: 'Notes counted 0' }));
        expect(panel.textContent).toContain('Notes counted 1');

        fireEvent.click(screen.getByRole('button', { name: 'Open Assistant', hidden: true }));
        expect(await screen.findByRole(role, { name: 'Assistant' })).toBeTruthy();
        expect(screen.queryByText(/Notes counted/)).toBeNull();
    });

    it.each([
        ['a phone, whose page it hides', 390, true],
        ['a tablet, whose page shows beside it', 800, false],
    ])('is modal on %s', async (_, width, modal) => {
        renderPage(width);
        const opener = screen.getByRole('button', { name: 'Open Notes' });
        opener.focus();
        fireEvent.click(opener);
        const panel = await screen.findByRole('dialog', { name: 'Notes' });
        expect(panel.getAttribute('aria-modal')).toBe(modal ? 'true' : null);
        fireEvent.keyDown(panel, { key: 'Escape' });
        await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Notes' })).toBeNull());
        await waitFor(() => expect(document.activeElement).toBe(opener));
    });

    it('closes from its header, giving the focus back to what opened it', async () => {
        renderPage(1440);
        const opener = screen.getByRole('button', { name: 'Open Notes' });
        opener.focus();
        fireEvent.click(opener);
        await screen.findByRole('region', { name: 'Notes' });
        // The owner's own buttons sit in the header, before Close.
        const reset = screen.getByRole('button', { name: 'Reset Notes' });
        expect(reset.parentElement?.nextElementSibling).toBe(screen.getByRole('button', { name: 'Close' }));
        fireEvent.click(screen.getByRole('button', { name: 'Close' }));
        expect(screen.queryByRole('region', { name: 'Notes' })).toBeNull();
        expect(document.activeElement).toBe(opener);
    });

    it('takes the width that the user drags or keys it to, which the browser keeps', async () => {
        localStorage.clear();
        renderPage(1440);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        const panel = await screen.findByRole('region', { name: 'Notes' });
        expect(panel.style.width).toBe('400px');
        const handle = await screen.findByRole('separator', { name: 'Resize the side panel' });
        expect(handle.getAttribute('aria-controls')).toBe(panel.id);
        handle.focus();
        fireEvent.keyDown(handle, { key: 'ArrowLeft' });
        expect(panel.style.width).toBe('416px');
        cleanup();

        renderPage(1440);
        fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
        expect((await screen.findByRole('region', { name: 'Notes' })).style.width).toBe('416px');
    });

    it('closes over the page as a link visits a page or a write lands on another, and stays docked beside it', async () => {
        const visit = (options: Partial<PendingVisit> = {}) => ({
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
        const fire = (type: 'before' | 'navigate', detail: object) =>
            act(() => void document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail, cancelable: true })));
        const open = async (role: 'dialog' | 'region') => {
            fireEvent.click(screen.getByRole('button', { name: 'Open Notes' }));
            return screen.findByRole(role, { name: 'Notes' });
        };

        renderPage(390);
        await open('dialog');
        fire('before', visit({ async: true }));
        fire('before', visit({ prefetch: true }));
        fire('before', visit({ method: 'post' }));
        expect(screen.getByRole('dialog', { name: 'Notes' })).toBeTruthy();
        fire('before', visit());
        expect(screen.queryByRole('dialog')).toBeNull();
        await open('dialog');
        fire('navigate', { page: {}, type: 'visit' });
        expect(screen.queryByRole('dialog')).toBeNull();

        await open('dialog');
        fireEvent.click(screen.getByRole('button', { name: 'Save Notes' }));
        fire('navigate', { page: {}, type: 'visit' });
        fireEvent.click(screen.getByRole('button', { name: 'Saved Notes' }));
        expect(screen.getByRole('dialog', { name: 'Notes' }), "the panel's own write keeps it").toBeTruthy();
        fire('navigate', { page: {}, type: 'visit' });
        expect(screen.queryByRole('dialog')).toBeNull();
        cleanup();

        renderPage(1440);
        await open('region');
        fire('before', visit());
        fire('navigate', { page: {}, type: 'visit' });
        expect(screen.getByRole('region', { name: 'Notes' })).toBeTruthy();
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
        expect(sheet.className).toContain('w-(--side-panel-width)');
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
        expect(sheet.previousElementSibling?.className).toContain('bg-black/10');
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
