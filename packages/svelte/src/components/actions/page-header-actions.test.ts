// @vitest-environment jsdom
import type { Action, RecordActionState } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import PageHeaderActions from '@/components/actions/page-header-actions.svelte';
import FormActionsBar from '@/components/form/form-actions-bar.svelte';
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
    showPage('/admin/calendar?month=2026-12', { panel: { path: '/admin', locale: 'en', catalogUrl: english } });
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
    window.history.replaceState({}, '', '/');
});

describe('PageHeaderActions', () => {
    it("runs an action at the page's own URL, whatever draws the page's content", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() => part(PageHeaderActions, { actions: [share], states: { 'share-calendar': {} } }));
        await fireEvent.click(screen.getByRole('button', { name: 'Share the calendar' }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
    });

    it('shows an action that the user may not run disabled, with why, and runs nothing', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(PageHeaderActions, {
                actions: [purge],
                states: { 'purge-cache': { disabled: true, tooltip: 'Only editors change the settings.' } },
            }),
        );
        const trigger = screen.getByRole('button', { name: "Purge the website's cache" });
        expect(trigger.getAttribute('aria-disabled')).toBe('true');
        expect(textOf(document.getElementById(trigger.getAttribute('aria-describedby') ?? ''))).toBe(
            'Only editors change the settings.',
        );
        await fireEvent.click(trigger);
        expect(post).not.toHaveBeenCalled();
    });

    it("folds into the menu of the form's bar on a phone", async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        await render(() =>
            part(PageDockProvider, null, () => [
                part(
                    PageHeader,
                    { title: 'Settings' },
                    { actions: () => part(PageHeaderActions, { actions: [purge], states: { 'purge-cache': {} } }) },
                ),
                part(FormActionsBar, { sticky: true }, () => [part('button', { type: 'button' }, 'Save')]),
            ]),
        );
        const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
        expect(within(bar as HTMLElement).getByRole('button', { name: 'More' })).toBeTruthy();
    });

    it("hides an action without a state, and shows a denial's notification instead of running", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(PageHeaderActions, {
                actions: [share, purge],
                states: { 'purge-cache': { authorizationNotification: 'Only editors change the settings.' } },
            }),
        );
        expect(screen.queryByRole('button', { name: 'Share the calendar' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: "Purge the website's cache" }));
        expect(toast).toHaveBeenCalledWith({ status: 'danger', title: 'Only editors change the settings.' });
        expect(post).not.toHaveBeenCalled();
    });

    it('asks before it runs the action that the address names, and opens none that the user may not run', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        window.history.replaceState({}, '', '/admin/calendar?month=2026-12&action=purge-cache');
        const unavailable: Record<string, RecordActionState>[] = [{}, { 'purge-cache': { disabled: true } }];
        for (const states of unavailable) await render(() => part(PageHeaderActions, { actions: [purge], states }));
        await tick();
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(replace).not.toHaveBeenCalled();
        cleanup();

        await render(() => part(PageHeaderActions, { actions: [purge], states: { 'purge-cache': {} } }));
        const dialog = await screen.findByRole('alertdialog', { name: "Purge the website's cache" });
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/calendar?month=2026-12' }));
        expect(post).not.toHaveBeenCalled();
        await fireEvent.click(within(dialog).getByRole('button', { name: "Purge the website's cache" }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/purge-cache', {}, expect.anything());
    });
});
