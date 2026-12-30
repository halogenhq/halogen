// @vitest-environment jsdom
import type { AiAccessState } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { expect, it, vi } from 'vitest';
import AiAccess from '@/components/ai-access.svelte';
import { english } from '@/test/catalog';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

const state: AiAccessState = {
    tokens: [],
    clients: [],
    tokensUrl: '/admin/access-tokens',
    clientsUrl: '/admin/ai-clients',
    isOwn: true,
    newToken: {
        scopes: ['read'],
        resources: [],
        expiresInDays: [30],
        defaultExpiresInDays: 30,
        confirmUrl: '/admin/confirm-password',
    },
    mcpUrl: 'http://localhost/admin/mcp',
};

it('keeps the URL of a page that the user left before the query was dropped', async () => {
    const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
    page.url = '/admin/profile?new_token=1';
    Object.assign(page.props, { panel: { locale: 'en', catalogUrl: english, path: '/admin', timezone: 'UTC' } });
    render(AiAccess, { state }).unmount();
    await new Promise((resolve) => setTimeout(resolve));
    expect(replace).not.toHaveBeenCalled();
});
