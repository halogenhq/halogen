// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { screen, within } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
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
});
