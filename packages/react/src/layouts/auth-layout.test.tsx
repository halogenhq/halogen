// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import AuthLayout from '@/layouts/auth-layout';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(() => ({
        props: { panel: { locale: 'en', brandName: 'The Forge', density: 'comfortable' }, translations },
    })),
    Head: () => null,
}));

afterEach(cleanup);

describe('AuthLayout', () => {
    it('starts its title and lead at the card’s start, the lead as the page description’s plain text', () => {
        render(
            <AuthLayout
                title="Log in to your account"
                description="Enter your email address and password below to log in"
            >
                <form aria-label="Log in" />
            </AuthLayout>,
        );
        const heading = screen.getByRole('heading', { level: 1, name: 'Log in to your account' });
        const header = heading.closest('[data-slot="card-header"]') as HTMLElement;
        expect(header.className).not.toMatch(/(^|\s)text-center(\s|$)/);
        const lead = screen.getByText('Enter your email address and password below to log in');
        expect(lead.tagName).toBe('P');
        expect(lead.className).toBe('page-description');
        expect(lead.closest('[data-halogen-auth-card]')).not.toBeNull();
        expect(lead.closest('[data-halogen-auth-card]')?.classList, "inset by a section's padding").toContain(
            'auth-card',
        );
    });

    it('starts the brand where the card does, in one column as wide as the card', () => {
        const { container } = render(
            <AuthLayout title="Log in to your account">
                <form aria-label="Log in" />
            </AuthLayout>,
        );
        const card = container.querySelector<HTMLElement>('[data-halogen-auth-card]')!;
        const column = card.parentElement!;
        expect(column.tagName).toBe('DIV');
        expect([...column.classList]).toEqual(expect.arrayContaining(['items-start', 'w-full', 'max-w-sm']));
        expect(column.firstElementChild?.textContent).toBe('TFThe Forge');
        expect(card.classList).not.toContain('max-w-sm');
    });
});
