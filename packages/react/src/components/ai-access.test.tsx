// @vitest-environment jsdom
import type { AiAccessState } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { render } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { AiAccess } from '@/components/ai-access';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        url: '/admin/profile?new_token=1',
        props: { panel: { locale: 'en', catalogUrl: english, path: '/admin', timezone: 'UTC' } },
    }),
}));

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
    render(<AiAccess state={state} />).unmount();
    await new Promise((resolve) => setTimeout(resolve));
    expect(replace).not.toHaveBeenCalled();
});
