import {
    followPage,
    holdUnsavedForm,
    type AiAccessState,
    type DevicesState,
    type MultiFactorAuthenticationState,
} from '@halogenhq/core';
import { HttpNetworkError, HttpResponseError, router } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { click, find, focus, get, labelled, press, recordVisits, said, server, settle, stage, type } from './harness';
import type { Mount, PageScene } from './scene';
import { scenePage } from './scene-page';

export type AccountsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

const email = { component: 'TextInput', name: 'email', label: 'Email address', required: true, autofocus: true };
const password = { component: 'TextInput', name: 'password', label: 'Password', required: true, type: 'password' };
const siteName = { component: 'TextInput', name: 'site_name', label: 'Site name', required: false };

const follows = (after: Element, before: Element) =>
    !!(before.compareDocumentPosition(after) & Node.DOCUMENT_POSITION_FOLLOWING);

// Registers a Vitest test for each page on which a user logs in, confirms who they are, lets a client in or changes
// their own account, and for a page of the host with a form. The suite fails as `runCorpus` does, on a console error or
// an axe violation.
export function runAccounts({ mount }: AccountsOptions): void {
    describe('the page', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { answers, requests } = server();
        const show = async (component: PageScene['component'], page: object, address?: string) => {
            await scene.clear();
            visits.length = 0;
            await scene.show({ component, address, props: { page: page as Record<string, unknown> } });
        };
        // The options of the visit that the page sent last, which `settle` follows once a test has answered it.
        const sent = async (count = 1) => {
            await waitFor(() => expect(visits).toHaveLength(count));
            return visits[count - 1];
        };
        const refuse = async (errors: Record<string, string>, count = 1) => {
            const { options } = await sent(count);
            await options.onError?.(errors, {} as never);
            options.onFinish?.({} as never);
            await settle();
        };
        const accept = async (flash: object = {}, count = 1) => {
            const { options } = await sent(count);
            options.onStart?.({} as never);
            await options.onSuccess?.({ props: {}, flash } as never, {} as never);
            options.onFinish?.({} as never);
            await settle();
        };

        describe('that logs in', () => {
            const login = (props: object = {}, own: object = {}) =>
                show('Halogen/Auth/Login', {
                    url: '/admin/login',
                    form: { columns: {}, components: [email, { ...password, ...own }] },
                    ...props,
                });

            afterEach(async () => {
                await scene.clear();
                await settle();
                vi.unstubAllGlobals();
            });

            it('says why the panel logged the user out', async () => {
                await login({ idleTimeout: 900 });
                await find({ text: "You were logged out because you weren't active for 15 minutes." });
                await scene.audit();
            });

            it('says that the login reached its limit', async () => {
                await login({ hasExpired: true });
                await find({ text: 'You were logged out because your login reached its time limit.' });
                await scene.audit();
            });

            it('takes the error of wrong details away as the user types the password again', async () => {
                const wrong = 'Your login details are wrong. Check them and try again.';
                await login();
                await type(await labelled(/^Email address/), 'ada@example.com');
                await type(await labelled(/^Password/), 'wrong');
                await click(await get('button', 'Log in'));
                await refuse({ email: wrong });
                await find({ text: wrong });
                await scene.audit();
                await type(await labelled(/^Password/), 'right');
                expect(screen.queryByText(wrong)).toBeNull();
            });

            it('says that the server gave the login no answer', async () => {
                await login();
                // The notification speaks the language of the visit that showed the page.
                const page = scenePage({ toasts: [] });
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
                const visit = { url: new URL('/admin/login', location.href), method: 'post', prefetch: false };
                document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit } }));
                const error = new HttpNetworkError('Network error', visit.url.href);
                document.dispatchEvent(new CustomEvent('inertia:networkError', { detail: { error } }));
                document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit } }));
                await find({ text: "The server didn't answer. Try again in a moment." });
            });

            it('shows the other ways to log in alone where there is no password, or says that it has none', async () => {
                const okta = { name: 'okta', label: 'Okta', url: '/admin/auth/okta' };
                await login({ form: undefined, socialProviders: [okta] });
                expect((await get('link', 'Continue with Okta')).getAttribute('href')).toBe('/admin/auth/okta');
                expect(screen.queryByLabelText(/^Password/)).toBeNull();
                expect(screen.queryByRole('button', { name: 'Log in' })).toBeNull();
                expect(screen.queryByText('Or')).toBeNull();
                await login({ form: undefined });
                await find({ text: 'No login is set up for this browser. Ask an administrator.' });
            });

            it("links to a forgotten password's page from under the password, or from under a hint's form", async () => {
                const requestPasswordResetUrl = '/admin/password-reset/request';
                await login({ requestPasswordResetUrl });
                const link = await get('link', 'Forgot password?');
                expect(follows(link, await labelled('Password'))).toBe(true);
                expect(follows(await get('button', 'Log in'), link)).toBe(true);
                await login({ requestPasswordResetUrl }, { hint: 'As on the website' });
                expect(follows(await get('link', 'Forgot password?'), await get('button', 'Log in'))).toBe(true);
            });

            describe('with a passkey', () => {
                const passkeyLoginUrl = '/admin/login/passkey';

                it('offers them as the browser fills in the login, and asks for one by a button', async () => {
                    const publicKey = { challenge: 'c' };
                    answers(() => ({ publicKey, mediation: 'conditional' }));
                    class PublicKeyCredential {
                        static parseRequestOptionsFromJSON = (options: unknown) => options;
                        static isConditionalMediationAvailable = () => Promise.resolve(true);
                        toJSON = () => ({ id: 'laptop' });
                    }
                    // The browser's own offer waits until the button's request aborts it.
                    const ask = vi.fn(({ signal, mediation }: { signal: AbortSignal; mediation?: string }) =>
                        mediation
                            ? new Promise((_, reject) =>
                                  signal.addEventListener('abort', () => reject(new Error('AbortError'))),
                              )
                            : Promise.resolve(new PublicKeyCredential()),
                    );
                    vi.stubGlobal('PublicKeyCredential', PublicKeyCredential);
                    vi.stubGlobal('navigator', { ...navigator, credentials: { get: ask } });
                    await login({ passkeyLoginUrl });
                    expect((await labelled<HTMLInputElement>(/^Email address/)).autocomplete).toBe('username webauthn');
                    await waitFor(() => expect(ask.mock.calls[0]?.[0].mediation).toBe('conditional'));
                    await click(await get('button', 'Log in with a passkey'));
                    const { path, data } = await sent();
                    expect(ask.mock.calls[0][0].signal.aborted).toBe(true);
                    expect(ask.mock.lastCall![0].mediation).toBeUndefined();
                    expect([path, data]).toEqual([passkeyLoginUrl, { credential: '{"id":"laptop"}', remember: false }]);
                });

                it('offers none in a browser that has none', async () => {
                    await login({ passkeyLoginUrl });
                    expect((await labelled<HTMLInputElement>(/^Email address/)).autocomplete).toBe('');
                    expect(screen.queryByRole('button', { name: 'Log in with a passkey' })).toBeNull();
                });
            });
        });

        describe('that resets a password', () => {
            const request = () =>
                show('Halogen/Auth/RequestPasswordReset', {
                    url: '/admin/forgot-password',
                    form: { columns: {}, components: [email] },
                    loginUrl: '/admin/login',
                    // Its users log in with a username, and the link still goes to an email address.
                    panel: { loginField: 'username' },
                });

            it('answers in the place of its form, from which the user sends the link again', async () => {
                await request();
                await screen.findByText(/^Enter your email address/);
                await type(await labelled(/^Email address/), 'ada@example.com');
                await click(await get('button', 'Send reset link'));
                await accept();
                const answer = await screen.findByText(/^If ada@example\.com has an account/);
                expect(document.activeElement, 'the answer takes the focus of the form that left').toBe(answer);
                expect(screen.queryByLabelText(/^Email address/)).toBeNull();
                await scene.audit();

                await click(await get('button', 'Send again'));
                await accept({}, 2);
                await find({ text: 'Link sent again, if the account exists' });
                expect(visits.map(({ data }) => data)).toEqual([
                    { email: 'ada@example.com' },
                    { email: 'ada@example.com' },
                ]);

                await click(await get('button', 'Send again'));
                await refuse({ email: 'Too many attempts. Try again in 40 seconds.' }, 3);
                await find({ text: 'Too many attempts. Try again in 40 seconds.' });
                expect(screen.queryByText('Link sent again, if the account exists')).toBeNull();

                await click(await get('button', 'Use another address'));
                expect((await labelled<HTMLInputElement>(/^Email address/)).value).toBe('ada@example.com');
            });

            it("shows the address of the user's link, and sends it with the new password", async () => {
                await show('Halogen/Auth/ResetPassword', {
                    url: '/admin/reset-password',
                    form: {
                        columns: {},
                        components: [
                            { ...email, readOnly: true },
                            { ...password, label: 'New password' },
                        ],
                    },
                    token: 'a-token',
                    email: 'ada@example.com',
                    isExpired: false,
                    requestPasswordResetUrl: '/admin/forgot-password',
                });
                expect((await labelled<HTMLInputElement>(/^Email address/)).value).toBe('ada@example.com');
                await scene.audit();
                await type(await labelled(/^New password/), 'correct horse');
                await click(await get('button', 'Reset password'));
                const { path, data } = await sent();
                expect(path).toBe('/admin/reset-password');
                expect(data).toMatchObject({ token: 'a-token', email: 'ada@example.com', password: 'correct horse' });
            });
        });

        describe('that confirms who the user is', () => {
            const app = { id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } };
            const confirm = (props: object = {}) =>
                show('Halogen/Auth/ConfirmPassword', {
                    url: '/admin/confirm-password',
                    providers: [],
                    provider: null,
                    hasPassword: true,
                    hasRecovery: false,
                    resendUrl: null,
                    cancelUrl: '/admin/profile',
                    ...props,
                });

            it('asks for their password, or for a code of their second factor', async () => {
                await confirm();
                await labelled('Password');
                expect((await get('link', 'Cancel')).getAttribute('href')).toBe('/admin/profile');
                await scene.audit();
                await confirm({ providers: [app], provider: 'app', hasRecovery: true });
                await waitFor(() => expect(document.activeElement?.tagName).toBe('INPUT'));
                expect(screen.queryByLabelText('Password')).toBeNull();
                await scene.audit();
            });

            it("takes a recovery code from a user without their app's phone", async () => {
                await confirm({ providers: [app], provider: 'app', hasRecovery: true });
                await click(await get('button', 'Use a recovery code'));
                expect((await labelled<HTMLInputElement>('Recovery code')).name).toBe('recovery_code');
                await click(await get('button', 'Use a code'));
                expect(screen.queryByLabelText('Recovery code')).toBeNull();
            });

            it('has a user with neither log in again', async () => {
                await confirm({ hasPassword: false });
                await find({ text: 'Your account has no password. Log in again to continue.' });
                expect(screen.queryByLabelText('Password')).toBeNull();
                await click(await get('button', 'Log in again'));
                const { method, path } = await sent();
                expect([method, path]).toEqual(['post', '/admin/logout']);
            });

            it('offers the other ways to confirm a login as links, each to its own', async () => {
                const url = '/admin/multi-factor-authentication/challenge';
                await show('Halogen/Auth/MultiFactorChallenge', {
                    url,
                    providers: [
                        app,
                        { id: 'email', label: 'Email code', input: { type: 'code', length: 6 } },
                        { id: 'pigeon', label: 'Pigeon', input: { type: 'code', length: 4 } },
                    ],
                    provider: 'app',
                    hasRecovery: false,
                    isLoggedIn: false,
                    loginUrl: '/admin/login',
                });
                const others = within(await get('navigation', 'Other ways to confirm'));
                expect(others.getAllByRole('link').map((link) => link.getAttribute('href'))).toEqual([
                    `${url}?provider=email`,
                    `${url}?provider=pigeon`,
                ]);
                await scene.audit();
            });
        });

        describe('that lets a client in', () => {
            const consent = (props: object = {}) =>
                show('Halogen/OAuth/Authorize', {
                    url: '/admin/oauth/authorize',
                    request: 'pending',
                    client: { name: 'Claude', host: 'claude.ai' },
                    redirectUri: 'https://claude.ai/callback',
                    scopes: [{ scope: 'read', label: 'Read records', isGranted: false }],
                    resources: [{ slug: 'posts', label: 'Posts' }],
                    selectedResources: [],
                    tenantOptions: [
                        { value: '1', label: 'The Forge' },
                        { value: '2', label: 'The Anvil' },
                    ],
                    isStepUp: false,
                    server: { url: '/admin/forge/api', label: 'HTTP API of The Forge' },
                    ...props,
                });
            const allow = () => get<HTMLButtonElement>('button', 'Allow');
            const allows = async (tenants: string[]) => {
                await click(await allow());
                const { path, data } = await sent();
                expect(path).toBe('/admin/oauth/authorize');
                expect(data).toEqual({ request: 'pending', allow: true, scopes: ['read'], resources: [], tenants });
            };

            it('names the server that the client asks for', async () => {
                await consent();
                await find({ text: 'It asks for access to the HTTP API of The Forge' });
                await scene.audit();
            });

            it("links to the client's site at the host that it names, and to no other", async () => {
                const at = (clientUri: string) => consent({ client: { name: 'Claude', host: 'claude.ai', clientUri } });
                await at('https://claude.ai');
                expect((await get('link', 'claude.ai')).getAttribute('href')).toBe('https://claude.ai/');
                await at('https://example.com');
                await find({ text: 'claude.ai' });
                expect(screen.queryByRole('link', { name: 'claude.ai' })).toBeNull();
            });

            it('lets it work wherever the user does unless they pick tenants', async () => {
                await consent();
                await allows([]);
                await consent();
                await allow();
                await click(screen.getAllByRole('radio', { name: 'Only these' })[1]);
                expect((await allow()).disabled).toBe(true);
                await click(await get('checkbox', 'The Anvil'));
                await allows(['2']);
            });

            it('starts on the tenants that the user picked before, even once they left them all', async () => {
                await consent({ isStepUp: true, selectedTenants: ['1'] });
                await allows(['1']);
                await consent({ isStepUp: true, selectedTenants: [] });
                expect((await allow()).disabled).toBe(true);
            });

            it('offers no tenants in a panel without them', async () => {
                await consent({ tenantOptions: undefined });
                await allow();
                expect(screen.queryByRole('checkbox', { name: 'The Forge' })).toBeNull();
                expect(screen.getAllByRole('radio', { name: 'Only these' })).toHaveLength(1);
            });
        });

        const settings = {
            page: { slug: 'settings', title: 'Settings', submit: true, form: { columns: {}, components: [siteName] } },
            record: { site_name: 'The Forge', $version: '"v1"' },
            fileUrls: {},
            downloadUrls: {},
            entryUrls: {},
            formActions: {},
            isProfile: false,
            headerWidgets: [],
            footerWidgets: [],
        };

        describe('with a form of the host', () => {
            const write = async (value: string) => {
                await show('Halogen/Pages/Show', settings, '/admin/settings');
                await type(await get('textbox', 'Site name'), value);
                await click(await get('button', 'Save changes'));
            };

            it("holds its Save in its one card, or in a phone's bar", async () => {
                const isInCard = async () => {
                    await show('Halogen/Pages/Show', settings, '/admin/settings');
                    return (await get('button', 'Save changes')).closest('[data-halogen-card]') !== null;
                };
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1280);
                expect(await isInCard()).toBe(true);
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                expect(await isInCard()).toBe(false);
            });

            it('asks which value to keep once another save came first, and saves it on that version', async () => {
                await write('The Anvil');
                expect((await sent()).data).toEqual({ site_name: 'The Anvil' });
                expect((await sent()).options.headers).toEqual({ 'If-Match': '"v1"' });
                await accept({ conflict: { theirs: { site_name: 'The Kiln' }, version: '"v2"' } });
                const dialog = await get('alertdialog', 'Someone else saved changes first');
                await scene.audit();
                await click(within(dialog).getByRole('radio', { name: 'Use theirs' }));
                await click(within(dialog).getByRole('button', { name: 'Save' }));
                expect((await sent(2)).data).toEqual({ site_name: 'The Kiln' });
                expect((await sent(2)).options.headers).toEqual({ 'If-Match': '"v2"' });
            });

            it('says that the server gave a save no answer, and sends it again as the user asks', async () => {
                await write('The Anvil');
                const { options } = await sent();
                options.onStart?.({} as never);
                await find({ text: 'Saving…' });
                expect(options.onNetworkError?.(new Error('dropped') as never)).toBe(false);
                options.onFinish?.({} as never);
                await waitFor(() => expect(screen.getAllByRole('alert').map(said).join()).toContain("didn't answer"));
                await scene.audit();
                await click(await get('button', 'Try again'));
                expect((await sent(2)).data).toEqual({ site_name: 'The Anvil' });
                expect((await sent(2)).options.headers).toEqual({ 'If-Match': '"v1"' });
                expect(document.activeElement).toBe(await get('button', 'Save changes'));
            });
        });

        describe("of the user's profile", () => {
            const accountDeletion = { url: '/admin/profile' };
            const profile = (props: object = {}, components: object[] = [siteName], address = '/admin/profile') => {
                const own = {
                    ...settings,
                    page: { ...settings.page, slug: 'profile', title: 'Profile', form: { columns: {}, components } },
                    isProfile: true,
                    ...props,
                };
                return show('Halogen/Pages/Show', own, address);
            };
            const section = (heading: string) => ({ component: 'Section', heading, children: [siteName] });
            const contents = async () => {
                const links = within(await get('navigation', 'Contents')).getAllByRole<HTMLAnchorElement>('link');
                for (const { hash } of links) expect(document.getElementById(hash.slice(1)), hash).not.toBeNull();
                return links.map(said);
            };

            it("links to its sections, the panel's own among them, each with its own save", async () => {
                await profile({ accountDeletion }, [section('About you')]);
                await get('button', 'Delete account');
                expect(await contents()).toEqual(['About you', 'Update password', 'Delete account']);
                const forms = screen
                    .getAllByRole('button', { name: 'Save changes' })
                    .map((button) => button.closest('form'));
                expect(new Set(forms).size).toBe(2);
                within(within(forms[0]!).getByRole('group', { name: 'About you' })).getByRole('heading');
                expect(forms[0]!.querySelectorAll('[data-halogen-card]')).toHaveLength(1);
                await scene.audit();
            });

            it('titles the fields that no section holds, and links to its parts only from three on', async () => {
                await profile();
                const group = await get('group', 'Your details');
                expect(group.querySelectorAll('[data-halogen-card]')).toHaveLength(1);
                const details = within(group);
                details.getByRole('textbox', { name: 'Site name' });
                details.getByRole('button', { name: 'Save changes' });
                const own = await get('group', 'Update password');
                within(own).getByRole('heading', { level: 2, name: 'Update password' });
                expect(own.querySelectorAll('input[type="password"]')).toHaveLength(3);
                expect(screen.queryByRole('navigation', { name: 'Contents' })).toBeNull();
                await profile({ accountDeletion });
                expect(await contents()).toEqual(['Your details', 'Update password', 'Delete account']);
            });

            it('leaves the password out of a panel without a password login', async () => {
                await profile({ withoutPasswordLogin: true, accountDeletion }, [
                    section('Account'),
                    section('About you'),
                ]);
                await get('button', 'Delete account');
                expect(await contents()).toEqual(['Account', 'About you', 'Delete account']);
                expect(screen.queryByRole('group', { name: 'Update password' })).toBeNull();
            });

            it('names no details where it holds AI access alone', async () => {
                await profile({ accountDeletion }, [{ component: 'AiAccess', name: 'ai_access' }]);
                await get('group', 'Update password');
                expect(screen.queryByRole('group', { name: 'Your details' })).toBeNull();
                expect(screen.queryByRole('link', { name: 'Your details' })).toBeNull();
            });

            it("shows the user's initials for a portrait that they don't have", async () => {
                const user = { id: 1, name: 'Linh Tran', email: 'linh@example.com' };
                const portrait = {
                    component: 'FileUpload',
                    name: 'avatar',
                    label: 'Portrait',
                    avatar: true,
                    image: true,
                };
                await profile({ auth: { user } }, [portrait]);
                await find({ text: 'LT' });
            });

            describe('and has a second factor, which', () => {
                const app = {
                    isEnabled: false,
                    isRecoverable: true,
                    canRegenerateRecoveryCodes: true,
                    recoveryCodesRemaining: 8,
                    codeLength: 6,
                };
                const confirmUrl = '/admin/confirm-password';
                const factors = (state: Partial<MultiFactorAuthenticationState>) =>
                    profile({ multiFactorAuthentication: { app, isRequired: false, confirmUrl, ...state } });
                const section = async () => within(await get('group', 'Two-factor authentication'));
                const url = '/admin/multi-factor-authentication';

                it('says whether each is on, and offers what the panel lets the user do', async () => {
                    await factors({
                        app: { ...app, isEnabled: true, recoveryCodesRemaining: 1 },
                        email: { isEnabled: false, codeLength: 6 },
                        passkeys: [{ id: 'abc', name: 'Laptop', createdAt: '2026-03-04T09:30:00Z' }],
                        isRequired: true,
                    });
                    const own = await section();
                    own.getByText('Asks for a second step when you log in');
                    expect(own.getAllByText('On')).toHaveLength(2);
                    expect(own.getAllByText('Off')).toHaveLength(1);
                    expect(own.getAllByRole('button', { name: 'Turn on' })).toHaveLength(1);
                    own.getByText('Laptop');
                    own.getByText('Added Mar 4, 2026');
                    own.getByRole('button', { name: 'New recovery codes' });
                    await scene.audit();
                    await factors({ app: { ...app, isEnabled: true, canRegenerateRecoveryCodes: false } });
                    const kept = await section();
                    kept.getByRole('button', { name: 'Turn off' });
                    expect(kept.queryByRole('button', { name: 'New recovery codes' })).toBeNull();
                });

                it('asks for one that the panel requires, until any is on', async () => {
                    const email = { isEnabled: false, codeLength: 6 };
                    const passkey = { id: 'abc', name: 'Laptop', createdAt: '2026-03-04T09:30:00Z' };
                    const asks = 'Asks for a second step when you log in. Turn on at least one.';
                    await factors({ email, passkeys: [], isRequired: true });
                    (await section()).getByText(asks);
                    for (const on of [{ email: { ...email, isEnabled: true } }, { email, passkeys: [passkey] }]) {
                        await factors({ ...on, isRequired: true });
                        expect((await section()).queryByText(asks)).toBeNull();
                    }
                });

                it('has no title of its own on the page that asks for one, which names it', async () => {
                    const multiFactorAuthentication = { app, isRequired: true, confirmUrl };
                    await show('Halogen/Auth/SetUpRequiredMultiFactorAuthentication', { multiFactorAuthentication });
                    await get('button', 'Set up');
                    expect(screen.getAllByRole('heading')).toHaveLength(1);
                });

                it('is set up in an app by a key, which its dialog asks for, as a QR code and as text', async () => {
                    answers(() => ({ secret: 'JBSWY3DPEHPK3PXP', url: 'otpauth://totp/x' }));
                    await factors({});
                    await click((await section()).getByRole('button', { name: 'Set up' }));
                    await get('img', 'QR code of the setup key');
                    expect(requests.map(({ method, url }) => [method, url])).toEqual([['get', `${url}/app/create`]]);
                    expect((await labelled('Setup key')).value).toBe('JBSWY3DPEHPK3PXP');
                    await get('button', 'Turn on');
                    await scene.audit();
                });

                it('asks who the user is before they enter anything', async () => {
                    answers(() => {
                        throw new HttpResponseError('Locked', { status: 423, data: '{}', headers: {} });
                    });
                    await factors({});
                    await click((await section()).getByRole('button', { name: 'Set up' }));
                    expect((await sent()).path).toBe(confirmUrl);
                    expect(screen.queryByText('Set up again')).toBeNull();
                });

                it('gives recovery codes once, which stay until the user has saved them', async () => {
                    const multiFactorAuthentication = { app, isRequired: false, confirmUrl };
                    await profile({ multiFactorAuthentication, flash: { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] } });
                    const dialog = await get('dialog', 'Recovery codes');
                    expect(dialog.textContent).toMatch(/aaaa-bbbb.*cccc-dddd/s);
                    await scene.audit();
                    await click(within(dialog).getByRole('button', { name: "I've saved them" }));
                    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                });

                it('goes, or has other recovery codes, once the user confirms it, without a code', async () => {
                    const confirm = async (index: number, name: string, title: string) => {
                        await factors({
                            app: { ...app, isEnabled: true },
                            email: { isEnabled: true, codeLength: 6 },
                        });
                        await click((await section()).getAllByRole('button', { name })[index]);
                        const dialog = within(await get('alertdialog', title));
                        expect(dialog.queryByLabelText('Code')).toBeNull();
                        expect(visits).toEqual([]);
                        await click(dialog.getByRole('button', { name }));
                        const { method, path } = await sent();
                        return [method, path];
                    };
                    expect(await confirm(0, 'Turn off', 'Turn off the authenticator app?')).toEqual([
                        'delete',
                        `${url}/app`,
                    ]);
                    expect(await confirm(1, 'Turn off', 'Turn off email codes?')).toEqual(['delete', `${url}/email`]);
                    expect(await confirm(0, 'New recovery codes', 'New recovery codes')).toEqual([
                        'post',
                        `${url}/app/recovery-codes`,
                    ]);
                });
            });

            describe('and lists their devices, which', () => {
                const logoutUrl = '/admin/forge/devices';
                const ago = (minutes: number) => new Date(Date.now() - minutes * 60_000).toISOString();
                const device = { isCurrent: false, lastActiveAt: ago(5), kind: 'mobile' } as const;
                const items: DevicesState['items'] = [
                    {
                        isCurrent: true,
                        lastActiveAt: ago(0),
                        browser: 'Safari',
                        system: 'macOS',
                        kind: 'desktop',
                        ipAddress: '192.0.2.30',
                    },
                    { ...device, browser: 'Chrome', system: 'Android', ipAddress: '192.0.2.20' },
                    { ...device, system: 'Linux' },
                    { isCurrent: false, lastActiveAt: ago(60) },
                ];

                it('names each by its browser, system, address and last use', async () => {
                    await profile({ devices: { logoutUrl, items, more: 1 } });
                    const devices = within(await get('group', 'Devices'));
                    const rows = devices.getAllByRole('listitem').map((row) => row.textContent!.replaceAll(/\s+/g, ''));
                    expect(rows).toEqual([
                        'SafarionmacOSThisdevice192.0.2.30',
                        'ChromeonAndroid192.0.2.20·Lastactive5minutesago',
                        'UnknownbrowseronLinuxLastactive5minutesago',
                        'UnknowndeviceLastactive1hourago',
                    ]);
                    devices.getByText('And 1 more device');
                    await scene.audit();
                });

                it('log out by the password, where the server can', async () => {
                    await profile({ devices: { logoutUrl } });
                    await find({ text: 'Log out every device but this one.' });
                    expect(within(await get('group', 'Devices')).queryByRole('list')).toBeNull();
                    await click(await get('button', 'Log out other devices'));
                    const dialog = await get('dialog', 'Log out your other devices?');
                    await type(within(dialog).getByLabelText('Current password'), 'secret');
                    await click(within(dialog).getByRole('button', { name: 'Log out other devices' }));
                    expect(await sent()).toMatchObject({
                        method: 'delete',
                        path: logoutUrl,
                        data: { password: 'secret' },
                    });
                    await profile({ devices: { items } });
                    await get('group', 'Devices');
                    expect(screen.queryByRole('button', { name: 'Log out other devices' })).toBeNull();
                });
            });

            it("turns the discussions' emails off at once", async () => {
                await profile({ discussionMail: { enabled: true, url: '/admin/profile/discussion-mail' } });
                const section = within(await get('group', 'Discussions'));
                await click(section.getByRole('switch', { name: 'Email me about discussions', checked: true }));
                expect(await sent()).toMatchObject({
                    method: 'put',
                    path: '/admin/profile/discussion-mail',
                    data: { enabled: false },
                });
                await scene.audit();
            });

            describe('and gives apps access', () => {
                const confirmUrl = '/admin/confirm-password';
                const newToken: AiAccessState['newToken'] = {
                    scopes: ['read'],
                    resources: [
                        { value: 'posts', label: 'Posts' },
                        { value: 'comments', label: 'Comments' },
                    ],
                    expiresInDays: [7, 30, 90],
                    defaultExpiresInDays: 30,
                    confirmUrl,
                };
                const mcpUrl = 'http://localhost/admin/mcp';
                const token = {
                    id: '01KC0Z3J1T6Q9M8V7X5N4B2A0R',
                    name: 'Claude Code',
                    grant: { scopes: ['read'], resources: ['Posts', 'Comments'] },
                    createdAt: '2026-12-09T03:00:00Z',
                    expiresAt: '2027-01-08T03:00:00Z',
                    isExpired: false,
                } satisfies AiAccessState['tokens'][number];
                const plainText = 'halogen_01KC0Z3J1T6Q9M8V7X5N4B2A0Rsecret';
                const access = (state: Partial<AiAccessState> = {}, address?: string) => {
                    const aiAccess = {
                        tokens: [],
                        clients: [],
                        tokensUrl: '/admin/access-tokens',
                        clientsUrl: '/admin/ai-clients',
                        isOwn: true,
                        newToken,
                        mcpUrl,
                        ...state,
                    };
                    // In the page's own form, which its dialog leaves alone.
                    const children = [siteName, { component: 'AiAccess', name: 'ai_access' }];
                    return profile({ aiAccess }, [{ ...section('Apps'), children }], address);
                };
                const name = async (value: string) => {
                    await click(await get('button', 'New token'));
                    await type(await labelled('Name'), value);
                };
                const create = async () => click(await get('button', 'Create token'));
                const refuses = (status: number, headers: Record<string, string> = {}) =>
                    answers(() => {
                        throw new HttpResponseError('Locked', { status, data: '{}', headers });
                    });

                it('by a token of what the user reaches, shown once, apart from the page that holds it', async () => {
                    answers(() => ({ plainText, token, mcpUrl }));
                    await access();
                    await name('Claude Code');
                    expect((await labelled('Name')).closest('div')!.textContent).toContain('*');
                    const read = await get('checkbox', 'View records');
                    expect(read.getAttribute('aria-checked')).toBe('true');
                    expect(screen.queryByRole('checkbox', { name: 'Create and edit records' })).toBeNull();
                    await click(await get('radio', 'Only these'));
                    await click(await get('checkbox', 'Posts'));
                    await click(await get('checkbox', 'Comments'));
                    await scene.audit();
                    await create();
                    await get('heading', 'Token created');
                    expect(requests.map(({ method, url, data }) => [method, url, data])).toEqual([
                        [
                            'post',
                            '/admin/access-tokens',
                            {
                                name: 'Claude Code',
                                scopes: ['read'],
                                resources: ['posts', 'comments'],
                                tenants: [],
                                expiresInDays: 30,
                            },
                        ],
                    ]);
                    expect((await labelled('Token')).value).toBe(plainText);
                    expect((await labelled('Address for AI apps')).value).toBe(mcpUrl);
                    await scene.audit();
                    expect(visits.map(({ options }) => options.only)).toEqual([['aiAccess']]);
                });

                it('by a token of a panel without an MCP server, which has no address for AI apps', async () => {
                    answers(() => ({ plainText, token }));
                    await access();
                    await name('Nightly import');
                    await create();
                    expect((await labelled('Token')).value).toBe(plainText);
                    expect(screen.queryByLabelText('Address for AI apps')).toBeNull();
                });

                it('in the tenants that the user picks, at least one', async () => {
                    answers(() => ({ plainText, token, mcpUrl }));
                    const tenants = [
                        { value: '1', label: 'The Forge' },
                        { value: '2', label: 'The Anvil' },
                    ];
                    const grant = { scopes: ['read' as const], tenants: ['The Anvil'] };
                    await access({ tokens: [{ ...token, grant }], newToken: { ...newToken!, tenants } });
                    await find({ text: 'View records · Everything you can open · The Anvil' });
                    await name('Digest script');
                    await click(await get('radio', 'Chosen tenants'));
                    await create();
                    await find({ text: 'Choose at least one tenant' });
                    expect(requests).toEqual([]);
                    await click(await get('checkbox', 'The Forge'));
                    await create();
                    await waitFor(() => expect(requests).toHaveLength(1));
                    expect(requests[0].data).toMatchObject({ resources: [], tenants: ['1'] });
                });

                it('once they confirm who they are, and opens New token again as they come back', async () => {
                    refuses(423);
                    await access();
                    await name('CI');
                    await create();
                    expect((await sent()).path).toBe(confirmUrl);
                    await access({}, '/admin/profile?tab=security&new_token=1');
                    await get('heading', 'New token');
                    const address = expect.objectContaining({ url: '/admin/profile?tab=security' });
                    await waitFor(() => expect(router.replace).toHaveBeenCalledExactlyOnceWith(address));
                    await access();
                    expect(screen.queryByRole('heading', { name: 'New token' })).toBeNull();
                    expect(router.replace).toHaveBeenCalledOnce();
                });

                it('and keeps what the user typed when a busy session refuses the token', async () => {
                    document.dispatchEvent(
                        new CustomEvent('inertia:navigate', { detail: { page: scenePage({ toasts: [] }) } }),
                    );
                    refuses(423, { 'retry-after': '1' });
                    await access();
                    await name('CI');
                    await create();
                    await find({ text: "The token couldn't be created. Try again." });
                    expect(requests).toHaveLength(1);
                    expect(visits).toEqual([]);
                    expect((await get<HTMLInputElement>('textbox', /^Name/)).value).toBe('CI');
                });

                it('or not, from Cancel, or Escape on a phone, which gives the focus back', async () => {
                    await access();
                    await click(await get('button', 'New token'));
                    await click(await get('button', 'Cancel'));
                    const isClosed = () =>
                        waitFor(() => expect(screen.queryByRole('heading', { name: 'New token' })).toBeNull());
                    await isClosed();
                    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                    await access();
                    const opener = await get('button', 'New token');
                    await focus(opener);
                    await click(opener);
                    const field = await labelled('Name');
                    await waitFor(() => expect(document.activeElement).toBe(field));
                    await press(field, 'Escape');
                    await isClosed();
                    await waitFor(() => expect(document.activeElement).toBe(opener));
                    expect(requests).toEqual([]);
                });

                it("and takes another user's token back, once the admin confirms it", async () => {
                    const tokensUrl = '/admin/staff/4/access-tokens';
                    const old = { ...token, name: 'Old laptop script', isExpired: true };
                    await access({ tokens: [old], isOwn: false, newToken: undefined, tokensUrl });
                    await find({ text: 'Expired' });
                    expect(screen.queryByRole('button', { name: 'New token' })).toBeNull();
                    await click(await get('button', 'Revoke Old laptop script'));
                    expect(visits).toEqual([]);
                    await click(await get('button', 'Revoke'));
                    const { method, path } = await sent();
                    expect([method, path]).toEqual(['delete', `${tokensUrl}/${token.id}`]);
                });

                it('and lists the connected clients alone in a panel that keeps no tokens', async () => {
                    const claude: AiAccessState['clients'][number] = {
                        id: '01KC0Z3J1T6Q9M8V7X5N4B2A0S',
                        name: 'Claude',
                        host: 'claude.ai',
                        servers: [
                            { label: 'MCP server', grant: { scopes: ['read'] }, issuer: 'https://idp.example.com' },
                            { label: 'HTTP API', grant: { scopes: ['read', 'write'] } },
                        ],
                        connectedAt: '2026-12-09T03:00:00Z',
                    };
                    await access({ tokensUrl: undefined, newToken: undefined, clients: [claude] });
                    const revoke = await get('button', 'Revoke Claude');
                    const listed = said(await get('region', 'AI access'))!;
                    expect(listed).toContain('MCP server · View records');
                    expect(listed).toContain('HTTP API · View records, Create and edit records');
                    expect(listed).toMatch(/Connected Dec 9, 2026/);
                    expect(listed).not.toContain('Access tokens');
                    expect(screen.queryByRole('button', { name: 'New token' })).toBeNull();
                    await click(revoke);
                    await click(await get('button', 'Revoke'));
                    const { method, path } = await sent();
                    expect([method, path]).toEqual(['delete', `/admin/ai-clients/${claude.id}`]);
                });
            });

            describe('and deletes the account', () => {
                it('once the user confirms it, and not as they cancel', async () => {
                    await profile({ accountDeletion });
                    await click(await get('button', 'Delete account'));
                    await scene.audit();
                    await click(await get('button', 'Cancel'));
                    await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                    await click(await get('button', 'Delete account'));
                    const dialog = await get('alertdialog', 'Delete your account?');
                    expect(visits).toEqual([]);
                    await click(within(dialog).getByRole('button', { name: 'Delete account' }));
                    const { method, path } = await sent();
                    expect([method, path]).toEqual(['delete', '/admin/profile']);
                });

                it('asks again as the user comes back from confirming who they are', async () => {
                    await profile({ accountDeletion }, undefined, '/admin/profile?tab=account&delete_account=1');
                    await get('alertdialog', 'Delete your account?');
                    // A reload of the page, or a step back to it, asks no more.
                    const address = expect.objectContaining({ url: '/admin/profile?tab=account' });
                    await waitFor(() => expect(router.replace).toHaveBeenCalledExactlyOnceWith(address));
                });

                it('says why the user may not, in place of the button', async () => {
                    const denial = 'Staff accounts close from the Staff list.';
                    const denied = { accountDeletion: { ...accountDeletion, denial } };
                    await profile(denied, undefined, '/admin/profile?delete_account=1');
                    expect(said(await get('note'))).toBe(denial);
                    expect(screen.queryByRole('button', { name: 'Delete account' })).toBeNull();
                    expect(screen.queryByRole('alertdialog')).toBeNull();
                    expect(router.replace).not.toHaveBeenCalled();
                });
            });
        });
    });
    describe('a login that nobody uses', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { answers, requests } = server();
        const LIMIT = 900;
        let secondsLeft: number;
        let isOnline: boolean;
        let isFollowed: boolean;
        let status: () => object;
        let stop: () => void;

        beforeEach(() => {
            vi.useFakeTimers({ shouldAdvanceTime: true });
            // The other tabs, which hear nothing. The panel follows the time once it listens to them.
            isFollowed = false;
            const quiet = class extends EventTarget {
                constructor() {
                    super();
                    isFollowed = true;
                }
                postMessage() {}
                close() {}
            };
            vi.stubGlobal('BroadcastChannel', quiet);
            [secondsLeft, isOnline] = [58, true];
            status = () => ({ secondsLeft });
            answers(({ method }) => {
                if (!isOnline) throw new HttpNetworkError('offline');
                return method === 'get' ? status() : undefined;
            });
            stop = followPage();
        });
        afterEach(async () => {
            await scene.clear();
            stop();
            vi.useRealTimers();
            vi.unstubAllGlobals();
        });

        const show = async (limit: object = { idleTimeout: LIMIT, reportsActivity: true }) => {
            const page = { panel: limit, form: { components: [] } };
            const shown: PageScene = { component: 'Halogen/Auth/Login', props: { page } };
            document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: scenePage(shown) } }));
            await scene.show(shown);
            await settle();
            if (Object.keys(limit).length) await waitFor(() => expect(isFollowed).toBe(true), { timeout: 5000 });
        };
        const pass = async (seconds: number) => {
            await vi.advanceTimersByTimeAsync(seconds * 1000);
            await settle();
        };
        const warning = () => screen.queryByRole('alertdialog', { name: 'Still there?' });
        const warned = () => get('alertdialog', 'Still there?');

        it('warns a minute before it ends, and goes on as the user says so', async () => {
            await show();
            await pass(LIMIT - 70);
            expect(warning()).toBeNull();
            await pass(12);
            const dialog = await warned();
            expect(said(dialog)).toMatch(/You'll be logged out in 5\d seconds\./);
            expect(said(dialog)).not.toContain("Changes you haven't saved");
            await scene.audit();
            const stay = await get('button', 'Stay logged in');
            await waitFor(() => expect(document.activeElement).toBe(stay));
            await click(stay);
            await waitFor(() => expect(warning()).toBeNull());
            expect(requests.map(({ method, url }) => `${method} ${url}`)).toEqual([
                'get /admin/idle',
                'post /admin/idle',
            ]);
        });

        it('says what the end loses, reads the time out once more, and ends as the user says so', async () => {
            const release = holdUnsavedForm();
            await show();
            await pass(LIMIT - 58);
            const dialog = await warned();
            expect(said(dialog)).toContain("Changes you haven't saved will be lost.");
            const status = within(dialog).getByRole('status');
            expect(said(status)).toBe('');
            await pass(42);
            expect(said(status)).toBe("You'll be logged out in 20 seconds.");
            await pass(5);
            expect(said(status)).toBe("You'll be logged out in 20 seconds.");
            release();
            await click(await get('button', 'Log out'));
            expect(visits.map(({ method, path }) => [method, path])).toEqual([['post', '/admin/logout']]);
        });

        it('tells of a login that ends anyway, and leaves the last minute to the user', async () => {
            status = () => ({ loginSecondsLeft: secondsLeft });
            await show({ loginSecondsLeft: LIMIT });
            await pass(LIMIT - 58);
            const dialog = await get('alertdialog', 'Your login is about to end');
            expect(said(dialog)).toMatch(/You'll be logged out in 5\d seconds\./);
            expect(within(dialog).queryByRole('button', { name: 'Stay logged in' })).toBeNull();
            await scene.audit();
            await click(await get('button', 'Close'));
            await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
            await pass(30);
            expect(screen.queryByRole('alertdialog')).toBeNull();
            expect(requests.map(({ method, url }) => `${method} ${url}`)).toEqual(['get /admin/idle']);
        });

        it('covers the page of a computer that slept until the server answers', async () => {
            await show();
            isOnline = false;
            vi.setSystemTime(Date.now() + 600_000);
            await pass(2);
            await get('alertdialog', "Checking that you're still logged in");
            isOnline = true;
            secondsLeft = 300;
            await pass(6);
            await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
        });

        it('asks the server for nothing in a panel without a limit', async () => {
            await show({});
            await pass(LIMIT);
            expect(requests).toEqual([]);
            expect(warning()).toBeNull();
        });
    });
}
