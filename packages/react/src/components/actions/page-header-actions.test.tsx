// @vitest-environment jsdom
import type { Action, RecordActionState } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { FormActionsBar } from '@/components/form/form-actions-bar';
import { PageDockProvider, PageHeader } from '@/components/patterns/page-header';
import { toast } from '@/lib/toast';
import { english } from '@/test/catalog';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };
const purge: Action = { name: 'purge-cache', label: "Purge the website's cache", requiresConfirmation: false };

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/calendar?month=2026-12',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
    window.history.replaceState({}, '', '/');
});

describe('PageHeaderActions', () => {
    it("runs an action at the page's own URL, whatever draws the page's content", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(<PageHeaderActions actions={[share]} states={{ 'share-calendar': {} }} />);
        fireEvent.click(screen.getByRole('button', { name: 'Share the calendar' }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
    });

    it('shows an action that the user may not run disabled, with why, and runs nothing', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(
            <PageHeaderActions
                actions={[purge]}
                states={{ 'purge-cache': { disabled: true, tooltip: 'Only editors change the settings.' } }}
            />,
        );
        const trigger = screen.getByRole('button', { name: "Purge the website's cache" });
        expect(trigger.getAttribute('aria-disabled')).toBe('true');
        expect(document.getElementById(trigger.getAttribute('aria-describedby') ?? '')?.textContent).toBe(
            'Only editors change the settings.',
        );
        fireEvent.click(trigger);
        expect(post).not.toHaveBeenCalled();
    });

    it("folds into the menu of the form's bar on a phone", () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        render(
            <PageDockProvider>
                <PageHeader
                    title="Settings"
                    actions={<PageHeaderActions actions={[purge]} states={{ 'purge-cache': {} }} />}
                />
                <FormActionsBar sticky>
                    <button type="button">Save</button>
                </FormActionsBar>
            </PageDockProvider>,
        );
        const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
        expect(within(bar as HTMLElement).getByRole('button', { name: 'More' })).toBeTruthy();
    });

    it("hides an action without a state, and shows a denial's notification instead of running", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(
            <PageHeaderActions
                actions={[share, purge]}
                states={{ 'purge-cache': { authorizationNotification: 'Only editors change the settings.' } }}
            />,
        );
        expect(screen.queryByRole('button', { name: 'Share the calendar' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: "Purge the website's cache" }));
        expect(toast).toHaveBeenCalledWith({ status: 'danger', title: 'Only editors change the settings.' });
        expect(post).not.toHaveBeenCalled();
    });

    it('asks before it runs the action that the address names, and opens none that the user may not run', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        window.history.replaceState({}, '', '/admin/calendar?month=2026-12&action=purge-cache');
        const unavailable: Record<string, RecordActionState>[] = [{}, { 'purge-cache': { disabled: true } }];
        for (const states of unavailable) render(<PageHeaderActions actions={[purge]} states={states} />);
        await act(async () => {});
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(replace).not.toHaveBeenCalled();
        cleanup();

        render(<PageHeaderActions actions={[purge]} states={{ 'purge-cache': {} }} />);
        const dialog = await screen.findByRole('alertdialog', { name: "Purge the website's cache" });
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/calendar?month=2026-12' }));
        expect(post).not.toHaveBeenCalled();
        fireEvent.click(within(dialog).getByRole('button', { name: "Purge the website's cache" }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/purge-cache', {}, expect.anything());
    });
});
