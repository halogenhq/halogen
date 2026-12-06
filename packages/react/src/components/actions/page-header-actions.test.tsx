// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../../crates/halogen/resources/lang/en.json';
import { PageHeaderActions } from '@/components/actions/page-header-actions';

const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/calendar?month=2026-12',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('PageHeaderActions', () => {
    it("runs an action at the page's own URL, whatever draws the page's content", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(<PageHeaderActions actions={[share]} />);
        fireEvent.click(screen.getByRole('button', { name: 'Share the calendar' }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
    });
});
