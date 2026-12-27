// @vitest-environment jsdom
import type { AuthLoginProps } from '@halogenhq/core';
import { http, router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Login from '@/pages/Auth/Login';
import { english } from '@/test/catalog';

afterEach(() => {
    cleanup();
    document.body.innerHTML = '';
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

const props = {
    form: {
        components: [
            { component: 'TextInput', name: 'email', label: 'Email address', required: true, autofocus: true },
            { component: 'TextInput', name: 'password', label: 'Password', required: true, type: 'password' },
        ],
    },
    url: '/admin/login',
} as unknown as AuthLoginProps;

const plain = `<div data-halogen-shell="auth"><form data-halogen-login>
    <input name="email"><input name="password" type="password">
</form></div>`;

const input = (name: string) => document.querySelector<HTMLInputElement>(`[data-halogen-login] [name="${name}"]`)!;

describe('the login page', () => {
    it('takes what the user types into the plain form until its own form replaces it, and the focus', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        document.body.insertAdjacentHTML('beforeend', plain);
        input('email').value = 'ada@example.com';
        input('email').focus();

        // Renders after the page and before either commits, as a key pressed meanwhile lands.
        function Typing() {
            input('password').value = 'secret';
            input('password').focus();
            return null;
        }
        render(
            <>
                <Login {...props} />
                <Typing />
            </>,
        );

        expect(document.querySelector('[data-halogen-shell]')).toBeNull();
        expect(screen.getByLabelText<HTMLInputElement>(/^Email address/).value).toBe('ada@example.com');
        const password = screen.getByLabelText<HTMLInputElement>(/^Password/);
        expect(password.value).toBe('secret');
        expect(document.activeElement).toBe(password);
    });

    it('says why the panel logged the user out', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        render(<Login {...props} idleTimeout={900} />);

        expect(screen.getByRole('status').textContent).toBe(
            "You were logged out because you weren't active for 15 minutes.",
        );
    });

    it('takes the error of wrong details away as the user types the password again', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        const wrong = 'Your login details are wrong. Check them and try again.';
        vi.spyOn(router, 'post').mockImplementation((_url, _data, options) => {
            options?.onError?.({ email: wrong }, {});
        });
        render(<Login {...props} />);
        fireEvent.change(screen.getByLabelText(/^Email address/), { target: { value: 'ada@example.com' } });
        fireEvent.change(screen.getByLabelText(/^Password/), { target: { value: 'wrong' } });
        fireEvent.click(screen.getByRole('button', { name: 'Log in' }));
        expect(screen.getByText(wrong)).toBeTruthy();

        fireEvent.change(screen.getByLabelText(/^Password/), { target: { value: 'right' } });
        expect(screen.queryByText(wrong)).toBeNull();
    });

    it("offers the user's passkeys in the login field's autofill, and a ceremony of its own on the button", async () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        const options = { publicKey: { challenge: 'c' }, mediation: 'conditional' };
        const request = vi.fn(() => Promise.resolve({ data: JSON.stringify(options) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        // The autofill's request waits for a passkey until the button's ceremony aborts it.
        const get = vi.fn(({ signal, mediation }: { signal: AbortSignal; mediation?: string }) =>
            mediation
                ? new Promise((_, reject) => signal.addEventListener('abort', () => reject(new Error('AbortError'))))
                : Promise.resolve(new (globalThis.PublicKeyCredential as unknown as new () => object)()),
        );
        vi.stubGlobal(
            'PublicKeyCredential',
            class {
                static parseRequestOptionsFromJSON = (publicKey: unknown) => publicKey;
                static isConditionalMediationAvailable = () => Promise.resolve(true);
                toJSON = () => ({ id: 'laptop' });
            },
        );
        vi.stubGlobal('navigator', { ...navigator, credentials: { get } });

        render(<Login {...props} passkeyLoginUrl="/admin/login/passkey" />);
        expect(screen.getByLabelText<HTMLInputElement>(/^Email address/).autocomplete).toBe('username webauthn');
        await waitFor(() => expect(get).toHaveBeenCalledWith(expect.objectContaining({ mediation: 'conditional' })));
        const autofill = get.mock.calls[0][0].signal;

        fireEvent.click(screen.getByRole('button', { name: 'Log in with a passkey' }));
        await waitFor(() => expect(post).toHaveBeenCalled());
        expect(autofill.aborted).toBe(true);
        expect(get).toHaveBeenLastCalledWith(expect.objectContaining({ mediation: undefined }));
        expect(post).toHaveBeenCalledWith(
            '/admin/login/passkey',
            { credential: '{"id":"laptop"}', remember: false },
            expect.anything(),
        );
    });

    it('leaves the passkeys out of a browser that has none, and of a panel that offers none', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        render(<Login {...props} passkeyLoginUrl="/admin/login/passkey" />);
        expect(screen.queryByRole('button', { name: 'Log in with a passkey' })).toBeNull();
        expect(screen.getByLabelText<HTMLInputElement>(/^Email address/).autocomplete).toBe('');
    });

    it('shows the other ways to log in alone on a panel without a password login, and says so when it has none', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        const { rerender } = render(
            <Login
                {...({ socialProviders: [{ name: 'okta', label: 'Okta', url: '/admin/auth/okta' }] } as AuthLoginProps)}
            />,
        );
        expect(screen.queryByLabelText(/^Password/)).toBeNull();
        expect(screen.queryByRole('button', { name: 'Log in' })).toBeNull();
        expect(screen.queryByText('Or')).toBeNull();
        expect(screen.getByRole('link', { name: 'Continue with Okta' }).getAttribute('href')).toBe('/admin/auth/okta');

        rerender(<Login {...({} as AuthLoginProps)} />);
        expect(screen.getByText('No login is set up for this browser. Ask an administrator.')).toBeTruthy();
    });

    describe("the link to a forgotten password's page", () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        const drawn = (password: object = {}) => {
            vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
            const [email, own] = props.form!.components;
            const form = { ...props.form, components: [email, { ...own, ...password }] } as AuthLoginProps['form'];
            render(<Login {...props} form={form} requestPasswordResetUrl="/admin/password-reset/request" />);
            return screen.getByRole('link', { name: 'Forgot password?' });
        };
        const follows = (after: Element, before: Element) =>
            !!(before.compareDocumentPosition(after) & Node.DOCUMENT_POSITION_FOLLOWING);

        it('comes between the password and the button in the tab order', () => {
            const link = drawn();
            expect(follows(link, screen.getByLabelText('Password'))).toBe(true);
            expect(follows(screen.getByRole('button', { name: 'Log in' }), link)).toBe(true);
        });

        it("goes under the button when the host's form gives the password's label line a hint", () => {
            const link = drawn({ hint: 'As on the website' });
            expect(follows(link, screen.getByRole('button', { name: 'Log in' }))).toBe(true);
        });
    });
});
