// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { toast } from '@/lib/toast';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };
const purge: Action = { name: 'purge-cache', label: "Purge the website's cache", requiresConfirmation: false };

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/calendar?month=2026-12',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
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
});
