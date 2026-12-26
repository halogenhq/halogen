// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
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
});
