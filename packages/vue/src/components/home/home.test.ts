// @vitest-environment jsdom
import type { DashboardProps } from '@halogenhq/core';
import { fireEvent, screen, within } from '@testing-library/vue';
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

describe('the home of an empty panel', () => {
    const guide = {
        resourceCommand: 'make resource Product',
        dashboardCommand: 'make dashboard Overview',
        accessFile: 'app/access.txt',
        docsUrl: 'https://example.com/quickstart',
    };

    it('gives the command, which its button copies, and the file of who can log in', async () => {
        const writeText = vi.fn(() => Promise.resolve());
        vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } });
        await draw({ guide });
        expect(screen.getByRole('heading', { level: 2, name: 'Add your first resource' })).toBeTruthy();
        for (const text of [guide.resourceCommand, guide.dashboardCommand, guide.accessFile]) {
            await fireEvent.click(screen.getByRole('button', { name: `Copy ${text}` }));
            expect(writeText).toHaveBeenLastCalledWith(text);
        }
        expect(screen.getByRole('link', { name: 'Read the docs' }).getAttribute('href')).toBe(guide.docsUrl);
        expect(screen.queryByText('Until you change it, only local development is open.')).toBeNull();
    });

    it('says that only local development is open while the server says so', async () => {
        await draw({ guide: { ...guide, isLocal: true } });
        expect(screen.getByText('Until you change it, only local development is open.')).toBeTruthy();
    });
});

describe('the home of a panel with resources', () => {
    it("draws the menu's pages under their groups, with New only where the user may create", async () => {
        await draw({}, menu);
        const shop = screen.getByRole('region', { name: 'Shop' });
        expect(within(shop).getByRole('link', { name: 'Orders' }).getAttribute('href')).toBe('/admin/orders');
        expect(within(shop).getByRole('link', { name: 'New order' }).getAttribute('href')).toBe('/admin/orders/create');
        const team = screen.getByRole('region', { name: 'Team' });
        expect(within(team).getAllByRole('link')).toHaveLength(1);
        expect(screen.queryByRole('region', { name: 'Recently opened' })).toBeNull();
        expect(screen.queryByText('Add your first resource')).toBeNull();
    });

    it('lists the records that the user opened last, with when', async () => {
        const record = { slug: 'orders', label: 'Order', edit: true };
        const records = [
            { ...record, key: '2', title: '#2', openedAt: new Date(Date.now() - 120_000).toISOString() },
            { ...record, key: '1', title: '#1', openedAt: new Date(Date.now() - 7_200_000).toISOString() },
        ];
        localStorage.setItem('halogen:recent-records', JSON.stringify({ owner: '1:/admin', records }));
        await draw({}, menu);
        const recent = within(screen.getByRole('region', { name: 'Recently opened' })).getAllByRole('link');
        expect(recent.map((row) => row.getAttribute('href'))).toEqual(['/admin/orders/2/edit', '/admin/orders/1/edit']);
        expect(recent.map((row) => row.querySelector('time')?.textContent)).toEqual(['2 minutes ago', '2 hours ago']);
    });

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

    it("names each hidden resource with the policy's method to check", async () => {
        const hiddenResources = [{ label: 'Products', policyMethod: 'ProductPolicy::viewAny()' }, { label: 'Brands' }];
        await draw({ hiddenResources });
        expect(screen.getByText('ProductPolicy::viewAny()').tagName).toBe('CODE');
        expect(screen.getAllByRole('listitem').map((line) => line.textContent?.trim())).toEqual([
            'Products is hidden from you. Check ProductPolicy::viewAny().',
            'Brands is hidden from you. No policy allows it.',
        ]);
    });

    it('says in one sentence that there is nothing to open', async () => {
        const { container } = await draw({});
        expect(container.textContent?.trim()).toBe('Nothing to open here yet.');
    });
});
