// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { screen, within } from '@testing-library/vue';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import PageHeaderActions from '@/components/actions/page-header-actions.vue';
import FormActionsBar from '@/components/form/form-actions-bar.vue';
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
            h(PageDockProvider, null, () => [
                h(
                    PageHeader,
                    { title: 'Settings' },
                    { actions: () => h(PageHeaderActions, { actions: [purge], states: { 'purge-cache': {} } }) },
                ),
                h(FormActionsBar, { sticky: true }, () => [h('button', { type: 'button' }, 'Save')]),
            ]),
        );
        const bar = screen.getByRole('button', { name: 'Save' }).closest('[data-sticky-action-bar]')!;
        expect(within(bar as HTMLElement).getByRole('button', { name: 'More' })).toBeTruthy();
    });
});
