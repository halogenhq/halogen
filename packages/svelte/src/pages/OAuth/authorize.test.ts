// @vitest-environment jsdom
import type { OauthAuthorizeProps, SharedProps } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import Authorize from '@/pages/OAuth/Authorize.svelte';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';

const shared = { panel: { path: '/admin', locale: 'en', catalogUrl: english } } as unknown as SharedProps &
    Record<string, unknown>;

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

beforeEach(() => showPage('/admin/oauth/authorize', shared));
afterEach(cleanup);

describe('the consent page', () => {
    it("links to the client's site at the host that it names, and to no other", async () => {
        const at = (clientUri: string) => props({ client: { name: 'Claude', host: 'claude.ai', clientUri } });
        await render(() => part(Authorize, at('https://claude.ai')));
        expect(screen.getByRole('link', { name: 'claude.ai' }).getAttribute('href')).toBe('https://claude.ai/');
        cleanup();

        await render(() => part(Authorize, at('https://example.com')));
        expect(screen.queryByRole('link')).toBeNull();
        expect(screen.getByText('claude.ai')).toBeTruthy();
    });
});
