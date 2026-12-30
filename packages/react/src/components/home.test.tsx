// @vitest-environment jsdom
import type { DashboardProps } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { Home } from '@/components/home';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

afterEach(() => {
    cleanup();
    localStorage.clear();
    vi.unstubAllGlobals();
});

function show(panel: object = {}, user = 1) {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin',
        props: {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, navigation: [], ...panel },
            auth: { user: { id: user } },
        },
    } as unknown as ReturnType<typeof usePage>);
}

function draw(props: Pick<DashboardProps, 'guide' | 'hiddenResources'>, panel: object = {}) {
    show(panel);
    return render(<Home {...props} />);
}

const orders = { label: 'Orders', url: '/admin/orders', activePattern: '/admin/orders*' };
const staff = { label: 'Staff', url: '/admin/staff', activePattern: '/admin/staff*' };
const menu = {
    navigation: [
        { label: 'Shop', items: [orders] },
        { label: 'Team', items: [staff] },
    ],
    creatableResources: [{ modelLabel: 'order', url: '/admin/orders/create' }],
};

describe('the home of a panel with resources', () => {
    it('follows a change of user, tenant or panel while it stays on the page', () => {
        const records = [
            { slug: 'orders', label: 'Order', key: '1', title: '#1', edit: false, openedAt: new Date().toISOString() },
        ];
        localStorage.setItem('halogen:recent-records', JSON.stringify({ owner: '1:/admin', records }));
        const { rerender } = draw({}, menu);
        const isListed = () => screen.queryByRole('region', { name: 'Recently opened' }) !== null;
        expect(isListed()).toBe(true);
        for (const [panel, user] of [
            [menu, 2],
            [{ ...menu, tenant: { url: 'https://example.com/anvil' } }, 1],
            [{ ...menu, path: '/store' }, 1],
        ] as const) {
            show(panel, user);
            rerender(<Home />);
            expect(isListed()).toBe(false);
            show(menu);
            rerender(<Home />);
            expect(isListed()).toBe(true);
        }
    });
});
