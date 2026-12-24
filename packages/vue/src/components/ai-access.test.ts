// @vitest-environment jsdom
import type { AiAccessState, AiClientItem } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { http, router } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { render as mount } from '@/test/render';
import AiAccess from '@/components/ai-access.vue';
import { toast } from '@/lib/toast';
import { english } from '@/test/catalog';

vi.mock('@/lib/toast', () => ({ toast: vi.fn() }));

const page = vi.hoisted(() => ({ url: '/admin/forge/profile' }));

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        url: page.url,
        props: {
            panel: {
                locale: 'en',
                catalogUrl: english,
                formattingLocale: 'en-GB',
                path: '/admin/forge',
                timezone: 'UTC',
            },
        },
    }),
}));

beforeEach(() => {
    for (const visit of ['visit', 'reload', 'delete', 'replace'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    page.url = '/admin/forge/profile';
});

const state = (overrides: Partial<AiAccessState> = {}): AiAccessState => ({
    tokens: [],
    clients: [],
    tokensUrl: '/admin/forge/access-tokens',
    clientsUrl: '/admin/forge/ai-clients',
    isOwn: true,
    newToken: {
        scopes: ['read'],
        resources: [
            { value: 'posts', label: 'Posts' },
            { value: 'comments', label: 'Comments' },
        ],
        expiresInDays: [7, 30, 90],
        defaultExpiresInDays: 30,
        confirmUrl: '/admin/confirm-password',
    },
    mcpUrl: 'http://localhost/admin/mcp',
    ...overrides,
});

const created = {
    plainText: 'halogen_01KC0Z3J1T6Q9M8V7X5N4B2A0Rsecret',
    token: {
        id: '01KC0Z3J1T6Q9M8V7X5N4B2A0R',
        name: 'Claude Code',
        grant: { scopes: ['read'], resources: ['Posts', 'Comments'] },
        createdAt: '2026-12-09T03:00:00Z',
        expiresAt: '2027-01-08T03:00:00Z',
        isExpired: false,
    },
    mcpUrl: 'http://localhost/admin/mcp',
};

describe('AiAccess', () => {
    it('offers New token only the scopes that the user reaches, Read ticked, and shows the token once', async () => {
        const request = vi.fn(() => Promise.resolve({ data: JSON.stringify(created) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await render(() => h(AiAccess, { state: state() }));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));

        expect(
            (screen.getByRole('checkbox', { name: 'View records' }) as HTMLButtonElement).getAttribute('aria-checked'),
        ).toBe('true');
        expect(screen.queryByRole('checkbox', { name: 'Create and edit records' })).toBeNull();
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'Claude Code' } });
        await fireEvent.click(screen.getByRole('radio', { name: 'Only these' }));
        await fireEvent.click(screen.getByRole('checkbox', { name: 'Posts' }));
        await fireEvent.click(screen.getByRole('checkbox', { name: 'Comments' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));

        await waitFor(() => expect(screen.getByRole('heading', { name: 'Token created' })).toBeTruthy());
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'post',
                url: '/admin/forge/access-tokens',
                data: {
                    name: 'Claude Code',
                    scopes: ['read'],
                    resources: ['posts', 'comments'],
                    tenants: [],
                    expiresInDays: 30,
                },
            }),
        );
        expect((screen.getByLabelText('Token') as HTMLInputElement).value).toBe(created.plainText);
        expect((screen.getByLabelText('Address for AI apps') as HTMLInputElement).value).toBe(created.mcpUrl);
        expect(router.reload).toHaveBeenCalledWith({ only: ['aiAccess'] });
    });

    it('limits a token to the tenants that the user picks, at least one, and names them in the list', async () => {
        const request = vi.fn(() => Promise.resolve({ data: JSON.stringify(created) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const tenants = [
            { value: '1', label: 'The Forge' },
            { value: '2', label: 'The Anvil' },
        ];
        const grant = { scopes: ['read'], tenants: ['The Anvil'] };
        await render(() =>
            h(AiAccess, {
                state: state({
                    tokens: [{ ...created.token, grant }],
                    newToken: { ...state().newToken!, tenants },
                }),
            }),
        );
        expect(screen.getByText('View records · Everything you can open · The Anvil')).toBeTruthy();

        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'Digest script' } });
        await fireEvent.click(screen.getByRole('radio', { name: 'Chosen tenants' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));
        expect(screen.getByText('Choose at least one tenant')).toBeTruthy();
        expect(request).not.toHaveBeenCalled();

        await fireEvent.click(screen.getByRole('checkbox', { name: 'The Forge' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ data: expect.objectContaining({ resources: [], tenants: ['1'] }) }),
        );
    });

    it('shows the token of a panel that serves its HTTP API alone without an address for AI apps', async () => {
        const apiOnly = { plainText: created.plainText, token: created.token };
        const request = vi.fn(() => Promise.resolve({ data: JSON.stringify(apiOnly) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await render(() => h(AiAccess, { state: state() }));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'Nightly import' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));

        await waitFor(() => expect(screen.getByRole('heading', { name: 'Token created' })).toBeTruthy());
        expect((screen.getByLabelText('Token') as HTMLInputElement).value).toBe(created.plainText);
        expect(screen.queryByLabelText('Address for AI apps')).toBeNull();
    });

    it("marks New token's Name required and closes it from Cancel", async () => {
        await render(() => h(AiAccess, { state: state() }));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        const name = screen.getByLabelText('Name');
        expect(name.parentElement?.querySelector('[aria-hidden="true"]')?.textContent).toBe('*');
        await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        await waitFor(() => expect(screen.queryByRole('heading', { name: 'New token' })).toBeNull());
    });

    it('gives the focus back to New token as Escape closes its sheet on a phone', async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        // jsdom scrolls nothing, and UI SDK's sheet scrolls itself into place.
        Element.prototype.scrollTo = () => {};
        await render(() => h(AiAccess, { state: state() }));
        const opener = screen.getByRole('button', { name: 'New token' });
        opener.focus();
        await fireEvent.click(opener);
        const name = await screen.findByLabelText('Name');
        await waitFor(() => expect(document.activeElement).toBe(name));
        await fireEvent.keyDown(name, { key: 'Escape' });
        await waitFor(() => expect(document.activeElement).toBe(opener));
    });

    it("creates a token from inside the profile's own form without submitting that form", async () => {
        const request = vi.fn(() => Promise.resolve({ data: JSON.stringify(created) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const profile = vi.fn((event: { preventDefault: () => void }) => event.preventDefault());
        await render(() => h('form', { onSubmit: profile }, h(AiAccess, { state: state() })));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'Claude Code' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));

        await waitFor(() => expect(screen.getByRole('heading', { name: 'Token created' })).toBeTruthy());
        expect(request).toHaveBeenCalledOnce();
        expect(profile).not.toHaveBeenCalled();
    });

    it('sends a user who has not confirmed it is them recently to the confirm page', async () => {
        const failure = new HttpResponseError('Locked', { status: 423, data: '{}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({
            request: () => Promise.reject(failure),
        } as unknown as ReturnType<typeof http.getClient>);
        await render(() => h(AiAccess, { state: state() }));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'CI' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));
        await waitFor(() => expect(router.visit).toHaveBeenCalledWith('/admin/confirm-password'));
    });

    it('keeps the form when the session stayed busy, whose 423 has Retry-After', async () => {
        const failure = new HttpResponseError('Locked', { status: 423, data: '', headers: { 'retry-after': '1' } });
        const request = vi.fn(() => Promise.reject(failure));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await render(() => h(AiAccess, { state: state() }));
        await fireEvent.click(screen.getByRole('button', { name: 'New token' }));
        await fireEvent.input(screen.getByLabelText('Name'), { target: { value: 'CI' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Create token' }));
        await waitFor(() =>
            expect(toast).toHaveBeenCalledWith({
                status: 'danger',
                title: "The token couldn't be created. Try again.",
            }),
        );
        expect(request).toHaveBeenCalledOnce();
        expect(router.visit).not.toHaveBeenCalled();
        expect((screen.getByLabelText('Name') as HTMLInputElement).value).toBe('CI');
    });

    it('opens New token again on the page that the confirm page returns to, and drops its query from the URL', async () => {
        page.url = '/admin/forge/profile?tab=security&new_token=1';
        await render(() => h(AiAccess, { state: state() }));
        expect(screen.getByRole('heading', { name: 'New token' })).toBeTruthy();
        await waitFor(() =>
            expect(router.replace).toHaveBeenCalledExactlyOnceWith({
                url: '/admin/forge/profile?tab=security',
                preserveScroll: true,
                preserveState: true,
            }),
        );
    });

    it('keeps the URL of a page that the user left before the query was dropped', async () => {
        page.url = '/admin/forge/profile?new_token=1';
        mount(() => () => h(AiAccess, { state: state() })).unmount();
        await new Promise((resolve) => setTimeout(resolve));
        expect(router.replace).not.toHaveBeenCalled();
    });

    it('leaves the URL alone on a profile that asks for no New token', async () => {
        await render(() => h(AiAccess, { state: state() }));
        expect(screen.queryByRole('heading', { name: 'New token' })).toBeNull();
        expect(router.replace).not.toHaveBeenCalled();
    });

    it("lists another user's tokens without New token, and revokes one once confirmed", async () => {
        await render(() =>
            h(AiAccess, {
                state: state({
                    tokens: [{ ...created.token, name: 'Old laptop script', isExpired: true }],
                    isOwn: false,
                    newToken: undefined,
                    tokensUrl: '/admin/forge/staff/4/access-tokens',
                }),
            }),
        );
        expect(screen.queryByRole('button', { name: 'New token' })).toBeNull();
        expect(screen.getByText('Expired')).toBeTruthy();
        expect(
            document.querySelector('.section-aside'),
            "another user's sits on their record, under its heading",
        ).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Revoke Old laptop script' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Revoke' }));
        await waitFor(() =>
            expect(router.delete).toHaveBeenCalledWith(
                '/admin/forge/staff/4/access-tokens/01KC0Z3J1T6Q9M8V7X5N4B2A0R',
                expect.anything(),
            ),
        );
    });

    it('lists the connected clients alone in a panel that keeps no tokens, and revokes one once confirmed', async () => {
        const claude: AiClientItem = {
            id: '01KC0Z3J1T6Q9M8V7X5N4B2A0S',
            name: 'Claude',
            host: 'claude.ai',
            servers: [
                { label: 'MCP server', grant: { scopes: ['read'] }, issuer: 'https://idp.example.com' },
                { label: 'HTTP API', grant: { scopes: ['read', 'write'] } },
            ],
            connectedAt: '2026-12-09T03:00:00Z',
        };
        await render(() =>
            h(AiAccess, { state: state({ tokensUrl: undefined, newToken: undefined, clients: [claude] }) }),
        );
        expect(screen.queryByText('Access tokens')).toBeNull();
        expect(screen.queryByRole('button', { name: 'New token' })).toBeNull();
        const issuer = screen.getByText('Managed by https://idp.example.com');
        expect([...issuer.classList], 'wraps on a phone').toEqual(
            expect.arrayContaining(['h-auto', 'whitespace-normal', 'wrap-anywhere']),
        );
        expect(screen.getByText('MCP server · View records', { exact: false })).toBeTruthy();
        expect(screen.getByText('HTTP API · View records, Create and edit records', { exact: false })).toBeTruthy();
        expect(screen.getByText('Connected 9 Dec 2026', { exact: false })).toBeTruthy();
        await fireEvent.click(screen.getByRole('button', { name: 'Revoke Claude' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Revoke' }));
        await waitFor(() =>
            expect(router.delete).toHaveBeenCalledWith(
                '/admin/forge/ai-clients/01KC0Z3J1T6Q9M8V7X5N4B2A0S',
                expect.anything(),
            ),
        );
    });
});
