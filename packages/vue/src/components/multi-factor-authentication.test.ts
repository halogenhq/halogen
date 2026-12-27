// @vitest-environment jsdom
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { http, router } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor, within } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import MultiFactorAuthentication from '@/components/multi-factor-authentication.vue';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ flash: {} as Record<string, unknown> }));

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        props: {
            panel: { locale: 'en', catalogUrl: english, formattingLocale: 'en-GB', path: '/admin', timezone: 'UTC' },
        },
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
    confirmUrl: '/admin/confirm-password',
    ...overrides,
});

describe('MultiFactorAuthentication', () => {
    it("lists the panel's factors with whether each is on, and how many recovery codes are left", async () => {
        await render(() =>
            h(MultiFactorAuthentication, {
                state: state({
                    app: { ...state().app!, isEnabled: true, recoveryCodesRemaining: 1 },
                    passkeys: [{ id: 'abc', name: 'Laptop', createdAt: '2026-03-04T09:30:00Z' }],
                    isRequired: true,
                }),
            }),
        );
        expect(screen.getByText('Asks for a second step when you log in. Turn on at least one.')).toBeTruthy();
        const left = screen.getByText(/^1 recovery code left\. Make new ones\./);
        expect(left.closest('p')!.className, 'the last codes are a warning').toContain('text-warning-text');
        expect(screen.getByRole('button', { name: 'New recovery codes' })).toBeTruthy();
        expect(screen.getAllByRole('button', { name: 'Turn on' })).toHaveLength(1);
        expect(screen.getByText('Laptop')).toBeTruthy();
        expect(screen.getByText('Added 4 Mar 2026')).toBeTruthy();
        expect(screen.getAllByText('On')).toHaveLength(2);
        expect(screen.getByText('Off')).toBeTruthy();
        // The panel's square status badges, and no filled button: the factors are choices of equal weight.
        for (const state of [...screen.getAllByText('On'), screen.getByText('Off')]) {
            expect(state.closest('[data-halogen-badge]')).not.toBeNull();
        }
        expect(screen.getAllByText('On')[0].closest('[data-halogen-color]')?.getAttribute('data-halogen-color')).toBe(
            'success',
        );
        for (const button of screen.getAllByRole('button')) expect(button.className).not.toContain('color-primary');
    });

    it('is a section named for the factors it groups', async () => {
        await render(() => h(MultiFactorAuthentication, { state: state() }));
        const section = screen.getByRole('group', { name: 'Two-factor authentication' });
        expect(section.hasAttribute('data-halogen-section')).toBe(true);
        expect(section.className).not.toContain('max-w-');
    });

    it("keeps a factor's icon beside its name in a narrow card, with its buttons under the text", async () => {
        await render(() => h(MultiFactorAuthentication, { state: state() }));
        const row = screen.getByText('Authenticator app').closest('[data-halogen-section] .divide-y > *')!;
        expect(row.className.split(' ')).not.toContain('flex-col');
        const [mark, body] = [...row.children];
        expect(mark.getAttribute('aria-hidden')).toBe('true');
        expect(body.firstElementChild!.className.split(' ')).toEqual(
            expect.arrayContaining(['flex-col', '@lg:flex-row']),
        );
        expect(body.contains(screen.getByRole('button', { name: 'Set up' }))).toBe(true);
    });

    it('leaves its heading to the set-up page, which has the same one', async () => {
        await render(() => h(MultiFactorAuthentication, { state: state({ isRequired: true }), variant: 'flat' }));
        expect(screen.queryByRole('heading')).toBeNull();
        expect(screen.getByRole('button', { name: 'Set up' })).toBeTruthy();
    });

    it('leaves out recovery codes that the panel keeps users from replacing', async () => {
        await render(() =>
            h(MultiFactorAuthentication, {
                state: state({ app: { ...state().app!, isEnabled: true, canRegenerateRecoveryCodes: false } }),
            }),
        );
        expect(screen.queryByRole('button', { name: 'New recovery codes' })).toBeNull();
    });

    it('sets the app up with a secret that it asks for as the dialog opens, as a QR code and as text', async () => {
        const request = vi.fn(() =>
            Promise.resolve({ data: JSON.stringify({ secret: 'JBSWY3DPEHPK3PXP', url: 'otpauth://totp/x' }) }),
        );
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await render(() => h(MultiFactorAuthentication, { state: state({ email: undefined }) }));
        await fireEvent.click(screen.getByRole('button', { name: 'Set up' }));
        await waitFor(() => expect(screen.getByRole('img', { name: 'QR code of the setup key' })).toBeTruthy());
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'get', url: '/admin/multi-factor-authentication/app/create' }),
        );
        expect((screen.getByLabelText('Setup key') as HTMLInputElement).value).toBe('JBSWY3DPEHPK3PXP');
        expect(screen.getByRole('button', { name: 'Turn on' })).toBeTruthy();
    });

    it("leads a user who hasn't confirmed it's them recently to the confirm page, before they enter anything", async () => {
        const locked = new HttpResponseError('Locked', { status: 423, data: '{}', headers: {} });
        const request = vi.fn(() => Promise.reject(locked));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        await render(() => h(MultiFactorAuthentication, { state: state({ email: undefined }) }));
        await fireEvent.click(screen.getByRole('button', { name: 'Set up' }));
        await waitFor(() => expect(visit).toHaveBeenCalledWith('/admin/confirm-password'));
        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('turns a factor off and replaces the recovery codes without a code, which the confirm page asks for', async () => {
        const remove = vi.spyOn(router, 'delete').mockImplementation(() => {});
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            h(MultiFactorAuthentication, {
                state: state({
                    app: { ...state().app!, isEnabled: true },
                    email: { isEnabled: true, codeLength: 6 },
                }),
            }),
        );
        const [app, email] = screen.getAllByRole('button', { name: 'Turn off' });
        await fireEvent.click(app);
        let dialog = screen.getByRole('alertdialog', { name: 'Turn off the authenticator app?' });
        expect(within(dialog).queryByLabelText('Code')).toBeNull();
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Turn off' }));
        await waitFor(() =>
            expect(remove).toHaveBeenLastCalledWith('/admin/multi-factor-authentication/app', expect.any(Object)),
        );

        await fireEvent.click(email);
        dialog = screen.getByRole('alertdialog', { name: 'Turn off email codes?' });
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Turn off' }));
        await waitFor(() =>
            expect(remove).toHaveBeenLastCalledWith('/admin/multi-factor-authentication/email', expect.any(Object)),
        );

        await fireEvent.click(screen.getByRole('button', { name: 'New recovery codes' }));
        dialog = screen.getByRole('alertdialog', { name: 'New recovery codes' });
        await fireEvent.click(within(dialog).getByRole('button', { name: 'New recovery codes' }));
        await waitFor(() =>
            expect(post).toHaveBeenCalledExactlyOnceWith(
                '/admin/multi-factor-authentication/app/recovery-codes',
                {},
                expect.any(Object),
            ),
        );
    });

    it('shows the recovery codes that the server flashed once, until the user says they saved them', async () => {
        page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] };
        await render(() => h(MultiFactorAuthentication, { state: state() }));
        const dialog = screen.getByRole('dialog', { name: 'Recovery codes' });
        expect(dialog.textContent).toContain('aaaa-bbbb');
        expect(dialog.textContent).toContain('cccc-dddd');
        await fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
        return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
    });

    it('keeps the recovery codes when a reload that carries no flash lands before the user saved them', async () => {
        page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] };
        const { rerender } = await render(() => h(MultiFactorAuthentication, { state: state() }));
        // The navigation's badges reload right after the page, and their response flashes nothing.
        page.flash = {};
        await rerender(() => h(MultiFactorAuthentication, { state: state() }));
        expect(screen.getByRole('dialog', { name: 'Recovery codes' }).textContent).toContain('aaaa-bbbb');
        await fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
        return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
    });
});
