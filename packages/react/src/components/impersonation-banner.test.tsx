// @vitest-environment jsdom
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { ImpersonationBanner } from '@/components/impersonation-banner';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

function renderBanner(impersonation: { stopUrl: string } | undefined) {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin',
        props: {
            panel: { path: '/admin', locale: 'en' },
            auth: { user: { id: 2, name: 'An Pham', email: 'an@example.com' }, impersonation },
            translations,
        },
    } as unknown as ReturnType<typeof usePage>);
    return render(<ImpersonationBanner />);
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('ImpersonationBanner', () => {
    it('names the user acted as, and stops with a DELETE to the stop URL', () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        renderBanner({ stopUrl: '/admin/impersonation' });

        expect(screen.getByRole('alert').textContent).toContain("You're acting as An Pham.");
        fireEvent.click(screen.getByRole('button', { name: 'Stop impersonating' }));
        expect(remove).toHaveBeenCalledWith('/admin/impersonation', expect.any(Object));
    });

    it('shows nothing outside an impersonation', () => {
        const { container } = renderBanner(undefined);
        expect(container.childElementCount).toBe(0);
    });
});
