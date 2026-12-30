// @vitest-environment jsdom
import type { DashboardProps } from '@halogenhq/core';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { Home } from '@/components/home';
import { english } from '@/test/catalog';
import { act, cleanup, render, showPage } from '@/test/draw';

afterEach(() => {
    cleanup();
    localStorage.clear();
    vi.unstubAllGlobals();
});

function show(panel: object = {}, user = 1) {
    showPage('/admin', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english, navigation: [], ...panel },
        auth: { user: { id: user } },
    });
}

function draw(props: Pick<DashboardProps, 'guide' | 'hiddenResources'>, panel: object = {}) {
    show(panel);
    return render(() => h(Home, props));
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
    it('follows a change of user, tenant or panel while it stays on the page', async () => {
        const records = [
            { slug: 'orders', label: 'Order', key: '1', title: '#1', edit: false, openedAt: new Date().toISOString() },
        ];
        localStorage.setItem('halogen:recent-records', JSON.stringify({ owner: '1:/admin', records }));
        await draw({}, menu);
        const isListed = () => screen.queryByRole('region', { name: 'Recently opened' }) !== null;
        expect(isListed()).toBe(true);
        for (const [panel, user] of [
            [menu, 2],
            [{ ...menu, tenant: { url: 'https://example.com/anvil' } }, 1],
            [{ ...menu, path: '/store' }, 1],
        ] as const) {
            await act(() => show(panel, user));
            expect(isListed()).toBe(false);
            await act(() => show(menu));
            expect(isListed()).toBe(true);
        }
    });
});
