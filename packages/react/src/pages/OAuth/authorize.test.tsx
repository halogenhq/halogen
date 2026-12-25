// @vitest-environment jsdom
import type { OauthAuthorizeProps, SharedProps } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Authorize from '@/pages/OAuth/Authorize';
import { english } from '@/test/catalog';

const shared = { panel: { path: '/admin', locale: 'en', catalogUrl: english } } as unknown as SharedProps;

const props = (overrides: Partial<OauthAuthorizeProps> = {}): OauthAuthorizeProps => ({
    ...shared,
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
    server: { url: 'http://localhost/admin/forge/api', label: 'HTTP API of The Forge' },
    ...overrides,
});

const allow = () => screen.getByRole('button', { name: 'Allow' }) as HTMLButtonElement;
const answer = (tenants: string[]) =>
    expect(router.post).toHaveBeenCalledWith(
        '/admin/oauth/authorize',
        { request: 'pending', allow: true, scopes: ['read'], resources: [], tenants },
        expect.anything(),
    );

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({ props: shared } as unknown as ReturnType<typeof usePage>);
    vi.spyOn(router, 'post').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the consent page', () => {
    it('names the server that the client asks for', () => {
        render(<Authorize {...props()} />);
        expect(screen.getByText('It asks for access to the HTTP API of The Forge')).toBeTruthy();
    });

    it("links to the client's site at the host that it names, and to no other", () => {
        const at = (clientUri: string) => props({ client: { name: 'Claude', host: 'claude.ai', clientUri } });
        render(<Authorize {...at('https://claude.ai')} />);
        expect(screen.getByRole('link', { name: 'claude.ai' }).getAttribute('href')).toBe('https://claude.ai/');
        cleanup();

        render(<Authorize {...at('https://example.com')} />);
        expect(screen.queryByRole('link')).toBeNull();
        expect(screen.getByText('claude.ai')).toBeTruthy();
    });

    it('lets a client work wherever the user does unless they pick tenants', () => {
        render(<Authorize {...props()} />);
        fireEvent.click(allow());
        answer([]);
        cleanup();

        render(<Authorize {...props()} />);
        fireEvent.click(screen.getAllByRole('radio', { name: 'Only these' })[1]);
        expect(allow().disabled).toBe(true);
        fireEvent.click(screen.getByRole('checkbox', { name: 'The Anvil' }));
        fireEvent.click(allow());
        answer(['2']);
    });

    it('starts on the tenants that the user limited the client to before, even once they left them all', () => {
        render(<Authorize {...props({ isStepUp: true, selectedTenants: ['1'] })} />);
        fireEvent.click(allow());
        answer(['1']);
        cleanup();

        render(<Authorize {...props({ isStepUp: true, selectedTenants: [] })} />);
        expect(allow().disabled).toBe(true);
    });

    it('offers no tenants in a panel without them', () => {
        render(<Authorize {...props({ tenantOptions: undefined })} />);
        expect(screen.queryByText('The Forge')).toBeNull();
        expect(screen.getAllByRole('radio', { name: 'Only these' })).toHaveLength(1);
    });
});
