// Every account page in the states that The Forge has no way to reach, as the props that a panel would send. Each is
// drawn in the document of The Forge's own reset request, so the panel, its theme and its catalog are the real ones.
import type { Page } from '@playwright/test';

/** The Forge's page, whose document each of the others takes. */
const HOST = '/admin/forgot-password';

const LONG_NAME = 'Nguyễn Hoàng Bảo Trâm Alexandrovna-Featherstonehaugh';
const LONG_EMAIL = 'alexandra.featherstonehaugh-montgomery+newsletters@subdomain.publishing-house.example.com';
const LONG_ERROR = 'The password must be at least 12 characters, with a letter, a number and a symbol.';

const email = {
    component: 'TextInput',
    name: 'email',
    label: 'Email address',
    type: 'email',
    required: true,
};
const password = (name: string, label: string) => ({
    component: 'TextInput',
    name,
    label,
    type: 'password',
    required: true,
    revealable: true,
});
const form = (...components: object[]) => ({ columns: { default: 1 }, components });

const app = { id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } };
const byEmail = { id: 'email', label: 'Email code', input: { type: 'code', length: 6 } };
const passkey = { id: 'passkey', label: 'Passkey', input: { type: 'passkey' } };
const hosted = {
    id: 'sms',
    label: 'Text message to the phone ending in 42',
    input: { type: 'code', length: 8 },
};
const passkeyOptions = {
    publicKey: { challenge: 'c2lnbi1pbg', rpId: 'localhost', allowCredentials: [] },
};

const loggedIn = { user: { id: 1, name: LONG_NAME, email: LONG_EMAIL } };
const url = HOST;

const challenge = (provider: string, others: object[] = [app, byEmail, passkey, hosted]) => ({
    component: 'Halogen/Auth/MultiFactorChallenge',
    props: {
        providers: others,
        provider,
        url,
        hasRecovery: true,
        isLoggedIn: false,
        loginUrl: '/admin/login',
        ...(provider === 'email' ? { resendUrl: url } : {}),
        ...(provider === 'passkey' ? { passkeyOptions } : {}),
    },
});
const confirm = (props: object) => ({
    component: 'Halogen/Auth/ConfirmPassword',
    props: {
        auth: loggedIn,
        url,
        providers: [],
        cancelUrl: '/admin',
        hasPassword: true,
        hasRecovery: false,
        ...props,
    },
});
const setUp = (isEnabled: boolean) => ({
    component: 'Halogen/Auth/SetUpRequiredMultiFactorAuthentication',
    props: {
        auth: loggedIn,
        continueUrl: isEnabled ? '/admin' : null,
        multiFactorAuthentication: {
            isRequired: true,
            confirmUrl: url,
            app: {
                isEnabled,
                isRecoverable: true,
                canRegenerateRecoveryCodes: isEnabled,
                recoveryCodesRemaining: isEnabled ? 1 : 0,
                codeLength: 6,
            },
            email: { isEnabled: false, codeLength: 6 },
            passkeys: isEnabled ? [{ id: '1', name: `${LONG_NAME}'s laptop`, createdAt: '2026-12-01T08:00:00Z' }] : [],
            providers: [
                {
                    id: 'sms',
                    label: hosted.label,
                    isEnabled: false,
                    actions: [{ name: 'set-up', label: 'Set up' }],
                },
            ],
        },
    },
});
const reset = (isExpired: boolean) => ({
    component: 'Halogen/Auth/ResetPassword',
    props: {
        form: form(
            { ...email, readOnly: true },
            password('password', 'New password'),
            password('password_confirmation', 'Confirm password'),
        ),
        url,
        token: 'token',
        email: LONG_EMAIL,
        isExpired,
        requestPasswordResetUrl: url,
    },
});
const authorize = (props: object) => ({
    component: 'Halogen/OAuth/Authorize',
    props: {
        auth: loggedIn,
        url,
        request: 'request',
        client: { name: 'Claude', host: 'claude.ai' },
        server: { label: 'MCP server of The Forge' },
        redirectUri: 'https://claude.ai/api/mcp/auth_callback',
        scopes: [
            { scope: 'read', label: 'Read records', isGranted: false },
            { scope: 'write', label: 'Create and edit records', isGranted: false },
            { scope: 'delete', label: 'Delete records', isGranted: false },
        ],
        resources: [],
        selectedResources: [],
        isStepUp: false,
        ...props,
    },
});
const error = (status: number, message = '') => ({
    component: 'Halogen/Error',
    props: { error: { status, message } },
});

type AccountPage = {
    component: string;
    props: Record<string, unknown>;
    errors?: Record<string, string>;
};

export const ACCOUNT_PAGES: Record<string, AccountPage> = {
    login: {
        component: 'Halogen/Auth/Login',
        props: {
            form: form(email, password('password', 'Password'), {
                component: 'Checkbox',
                name: 'remember',
                label: 'Remember me',
                required: false,
            }),
            url,
            requestPasswordResetUrl: url,
            registrationUrl: url,
            passkeyLoginUrl: url,
            socialProviders: [
                { name: 'github', label: 'GitHub', url },
                { name: 'google', label: 'Google', url },
                { name: 'sso', label: 'Featherstonehaugh Publishing single sign-on', url },
            ],
        },
        errors: { email: 'These credentials do not match our records.' },
    },
    register: {
        component: 'Halogen/Auth/Register',
        props: {
            form: form(
                { component: 'TextInput', name: 'name', label: 'Name', required: true },
                email,
                password('password', 'Password'),
                password('password_confirmation', 'Confirm password'),
            ),
            url,
            loginUrl: '/admin/login',
        },
        errors: {
            name: 'The name field is required.',
            email: `An account with ${LONG_EMAIL} exists already.`,
            password: LONG_ERROR,
        },
    },
    'forgot password': {
        component: 'Halogen/Auth/RequestPasswordReset',
        props: { form: form(email), url, loginUrl: '/admin/login' },
        errors: { email: 'Please wait 42 seconds before you ask for another link.' },
    },
    'reset password': { ...reset(false), errors: { password: LONG_ERROR } },
    'an expired reset link': reset(true),
    'verify email': {
        component: 'Halogen/Auth/EmailVerificationPrompt',
        props: { auth: loggedIn, email: LONG_EMAIL },
    },
    'challenge by app': {
        ...challenge('app'),
        errors: { code: 'The code is invalid or has expired.' },
    },
    'challenge by email': {
        ...challenge('email'),
        errors: { code: 'The code is invalid or has expired.' },
    },
    'challenge by passkey': challenge('passkey'),
    'challenge by the host': challenge('sms'),
    'challenge by one method': challenge('app', [app]),
    'confirm by password': { ...confirm({}), errors: { password: 'The password is incorrect.' } },
    'confirm by app': confirm({ providers: [app, passkey], provider: 'app', hasRecovery: true }),
    'confirm by email': confirm({
        providers: [byEmail, app],
        provider: 'email',
        hasRecovery: true,
        resendUrl: url,
    }),
    'confirm by passkey': confirm({
        providers: [passkey, app],
        provider: 'passkey',
        hasRecovery: true,
        passkeyOptions,
    }),
    'confirm without a password': confirm({ hasPassword: false }),
    'set up a second factor': setUp(false),
    'a second factor set up': setUp(true),
    authorize: authorize({}),
    'authorize narrowed': authorize({
        client: {
            name: 'Featherstonehaugh Publishing Assistant',
            host: 'assistant.subdomain.publishing-house.example.com',
        },
        redirectUri: 'https://assistant.subdomain.publishing-house.example.com/integrations/oauth/callback/production',
        isStepUp: true,
        scopes: [
            { scope: 'read', label: 'Read records', isGranted: true },
            { scope: 'write', label: 'Create and edit records', isGranted: false },
        ],
        resources: [
            { slug: 'posts', label: 'Posts' },
            { slug: 'subscribers', label: 'Newsletter subscribers and their consents' },
            { slug: 'meetups', label: 'Meetups' },
        ],
        selectedResources: ['posts'],
        tenantOptions: [
            { value: '1', label: 'The Forge' },
            { value: '2', label: 'Featherstonehaugh Quarterly Review' },
        ],
        selectedTenants: ['1'],
    }),
    'error 402': error(402, 'Featherstonehaugh Quarterly Review has no active subscription.'),
    ...Object.fromEntries([403, 404, 419, 429, 500, 503].map((status) => [`error ${status}`, error(status)])),
};

/** Opens the account page `name`, whose form answers with its errors. `panel` replaces parts of the panel. */
export async function openAccountPage(page: Page, name: string, panel: object = {}) {
    const { component, props, errors = {} } = ACCOUNT_PAGES[name];
    let answer: Record<string, unknown> = {};
    await page.unrouteAll();
    await page.route(
        ({ pathname }) => pathname === HOST,
        async (route) => {
            const request = route.request();
            if (request.method() === 'POST') {
                const body = JSON.stringify({ ...answer, props: { ...(answer.props as object), errors } });
                return route.fulfill({
                    contentType: 'application/json',
                    headers: { 'X-Inertia': 'true' },
                    body,
                });
            }
            if (request.resourceType() !== 'document') return route.fulfill({ json: passkeyOptions });
            const response = await route.fetch();
            const html = (await response.text()).replace(
                /(<script data-page="app"[^>]*>)([\s\S]*?)(<\/script>)/,
                (_, open: string, json: string, close: string) => {
                    const own = JSON.parse(json);
                    answer = {
                        ...own,
                        component,
                        props: {
                            ...own.props,
                            form: undefined,
                            ...props,
                            panel: { ...own.props.panel, ...panel },
                        },
                    };
                    return open + JSON.stringify(answer).replaceAll('<', '\\u003c') + close;
                },
            );
            return route.fulfill({ response, body: html });
        },
    );
    await page.goto(HOST);
    await page.getByRole('heading', { level: 1 }).waitFor();
}
