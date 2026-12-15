// @vitest-environment jsdom
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { MultiFactorAuthentication } from '@/components/multi-factor-authentication';
import { qrCode } from '@/lib/qr-code';

const page = vi.hoisted(() => ({ flash: {} as Record<string, unknown> }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        props: { panel: { locale: 'en', path: '/admin', timezone: 'UTC' }, translations },
        flash: page.flash,
    }),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    page.flash = {};
});

const state = (overrides: Partial<MultiFactorAuthenticationState> = {}): MultiFactorAuthenticationState => ({
    app: {
        isEnabled: false,
        isRecoverable: true,
        canRegenerateRecoveryCodes: true,
        recoveryCodesRemaining: 8,
        codeLength: 6,
    },
    email: { isEnabled: false, codeLength: 6 },
    passkeys: undefined,
    isRequired: false,
    ...overrides,
});

describe('qrCode', () => {
    it('draws each dark module as one unit square, inside a quiet zone of four modules', () => {
        const { size, path } = qrCode('otpauth://totp/Forge:ann?secret=JBSWY3DPEHPK3PXP');
        // The smallest code is 21 modules wide, and the quiet zone adds 4 on each side.
        expect(size).toBeGreaterThanOrEqual(21 + 8);
        expect(path).toMatch(/^(M\d+ \d+h1v1h-1z)+$/);
        expect(path.startsWith('M4 4h1v1h-1z')).toBe(true);
    });
});

describe('MultiFactorAuthentication', () => {
    it("lists the panel's factors with whether each is on, and how many recovery codes are left", () => {
        render(
            <MultiFactorAuthentication
                state={state({
                    app: { ...state().app!, isEnabled: true, recoveryCodesRemaining: 1 },
                    passkeys: [{ id: 'abc', name: 'Laptop', createdAt: '2026-03-04T09:30:00Z' }],
                    isRequired: true,
                })}
            />,
        );
        expect(screen.getByText('This panel requires at least one of these.', { exact: false })).toBeTruthy();
        expect(screen.getByText('1 recovery code left')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'New recovery codes' })).toBeTruthy();
        expect(screen.getAllByRole('button', { name: 'Turn on' })).toHaveLength(1);
        expect(screen.getByText('Laptop')).toBeTruthy();
        expect(screen.getAllByText('On')).toHaveLength(2);
        expect(screen.getByText('Off')).toBeTruthy();
    });

    it("is a section card as wide as the profile's others, named for the factors it groups", () => {
        render(<MultiFactorAuthentication state={state()} />);
        const section = screen.getByRole('group', { name: 'Multi-factor authentication' });
        expect(section.hasAttribute('data-halogen-section')).toBe(true);
        expect(section.className.split(' ')).toContain('section-card');
        expect(section.className).not.toContain('max-w-');
        expect(section.querySelector('h2')!.classList).toContain('text-section-title');
    });

    it("keeps a factor's icon beside its name on a phone, with its buttons under the text", () => {
        render(<MultiFactorAuthentication state={state()} />);
        const row = screen.getByText('Authenticator app').closest('[data-halogen-section] .divide-y > *')!;
        expect(row.className.split(' ')).not.toContain('flex-col');
        const [mark, body] = [...row.children];
        expect(mark.getAttribute('aria-hidden')).toBe('true');
        expect(body.className.split(' ')).toEqual(expect.arrayContaining(['flex-col', 'sm:flex-row']));
        expect(body.contains(screen.getByRole('button', { name: 'Set up' }))).toBe(true);
    });

    it('leaves out recovery codes that the panel keeps users from replacing', () => {
        render(
            <MultiFactorAuthentication
                state={state({ app: { ...state().app!, isEnabled: true, canRegenerateRecoveryCodes: false } })}
            />,
        );
        expect(screen.queryByRole('button', { name: 'New recovery codes' })).toBeNull();
    });

    it('sets the app up with a secret that it asks for as the dialog opens, as a QR code and as text', async () => {
        const request = vi.fn(() =>
            Promise.resolve({ data: JSON.stringify({ secret: 'JBSWY3DPEHPK3PXP', url: 'otpauth://totp/x' }) }),
        );
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        render(<MultiFactorAuthentication state={state({ email: undefined })} />);
        fireEvent.click(screen.getByRole('button', { name: 'Set up' }));
        await waitFor(() => expect(screen.getByRole('img', { name: 'QR code of the setup key' })).toBeTruthy());
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'get', url: '/admin/multi-factor-authentication/app/create' }),
        );
        expect((screen.getByLabelText('Setup key') as HTMLInputElement).value).toBe('JBSWY3DPEHPK3PXP');
        expect(screen.getByRole('button', { name: 'Turn on' })).toBeTruthy();
    });

    it('shows the recovery codes that the server flashed once, until the user says they saved them', () => {
        page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] };
        render(<MultiFactorAuthentication state={state()} />);
        const dialog = screen.getByRole('dialog', { name: 'Recovery codes' });
        expect(dialog.textContent).toContain('aaaa-bbbb');
        expect(dialog.textContent).toContain('cccc-dddd');
        fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
        return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
    });
});
