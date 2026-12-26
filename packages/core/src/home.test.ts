import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { NavigationItem, Resource, ResourceRecord } from './contract.gen';
import { hiddenResourceText, homeGroups, homeRecords } from './home';
import { replacePlaceholders, type Translator } from './i18n';
import { recentRecords, rememberRecord } from './recent-records';

const item = (label: string, url: string, children?: NavigationItem[]): NavigationItem => ({
    label,
    url,
    activePattern: `${url}*`,
    children,
});

describe('homeGroups', () => {
    it("keeps the menu's groups and order, with each child after its parent", () => {
        const groups = homeGroups({
            path: '/admin',
            navigation: [
                { items: [item('About', '/admin/about')] },
                { label: 'Shop', items: [item('Orders', '/admin/orders', [item('Refunds', '/admin/refunds')])] },
                { label: 'Empty', items: [] },
            ],
        });
        expect(groups.map(({ label, items }) => [label, items.map(({ item }) => item.label)])).toEqual([
            [undefined, ['About']],
            ['Shop', ['Orders', 'Refunds']],
        ]);
    });

    it("offers a record's creation only on a resource that the user may create in, by page or by modal", () => {
        const orders = { modelLabel: 'order', url: '/admin/orders/create' };
        const tags = { modelLabel: 'tag', url: '/admin/tags?create=1' };
        const [group] = homeGroups({
            path: '/admin',
            navigation: [{ items: ['orders', 'tags', 'staff'].map((slug) => item(slug, `/admin/${slug}`)) }],
            creatableResources: [orders, tags],
        });
        expect(group?.items.map(({ create }) => create)).toEqual([orders, tags, undefined]);
    });

    it('is empty without a menu', () => {
        expect(homeGroups({ path: '/admin' })).toEqual([]);
    });
});

describe('homeRecords', () => {
    const KEY = 'halogen:recent-records';
    let stored: Map<string, string>;
    beforeEach(() => {
        stored = new Map();
        vi.stubGlobal('localStorage', {
            getItem: (key: string) => stored.get(key) ?? null,
            setItem: (key: string, value: string) => void stored.set(key, value),
        });
        vi.useFakeTimers({ now: new Date('2026-12-26T09:00:00Z') });
    });
    afterEach(() => {
        vi.useRealTimers();
        vi.unstubAllGlobals();
    });

    const owner = {
        auth: { user: { id: 1 } },
        panel: { path: '/admin', navigation: [{ items: [{ ...item('Orders', '/admin/orders'), icon: 'package' }] }] },
    };
    const open = (key: string, component = 'Halogen/Resources/Edit') =>
        rememberRecord({
            component,
            props: {
                ...owner,
                resource: {
                    slug: 'orders',
                    modelLabel: 'Order',
                    recordRouteKeyName: 'id',
                    recordTitleAttribute: 'number',
                },
                record: { id: key, number: `#${key}` },
            } as unknown as { resource: Resource; record: ResourceRecord },
        });

    it('gives the last five records, newest first, each with its link, its icon and when it was opened', () => {
        for (const key of ['1', '2', '3', '4', '5', '6', '3']) open(key);
        open('7', 'Halogen/Resources/Index');
        const records = homeRecords(owner);
        expect(records.map(({ key }) => key)).toEqual(['3', '6', '5', '4', '2']);
        expect(records[0]).toMatchObject({
            label: 'Order',
            url: '/admin/orders/3/edit',
            icon: 'package',
            openedAt: '2026-12-26T09:00:00.000Z',
        });
    });

    it('leaves out the records of a resource that the menu no longer lists, and those of another user, tenant or panel', () => {
        open('1');
        expect(homeRecords({ ...owner, panel: { path: '/admin', navigation: [] } })).toEqual([]);
        expect(homeRecords({ ...owner, auth: { user: { id: 2 } } })).toEqual([]);
        const { panel } = owner;
        expect(homeRecords({ ...owner, panel: { ...panel, tenant: { url: 'https://example.com/anvil' } } })).toEqual(
            [],
        );
        expect(recentRecords({ ...owner, panel: { path: '/store' } })).toEqual([]);
        expect(recentRecords({ auth: owner.auth })).toEqual([]);
        expect(recentRecords(owner)).toHaveLength(1);
    });

    it('drops the records that were stored without their panel', () => {
        const record = { slug: 'orders', label: 'Order', key: '1', title: '#1', edit: false };
        stored.set(KEY, JSON.stringify({ owner: '1', records: [record] }));
        expect(homeRecords(owner)).toEqual([]);
    });
});

describe('hiddenResourceText', () => {
    it("splits the sentence at the policy's method", () => {
        const t: Translator = (_, words = {}) => replacePlaceholders(':label is hidden. :policy refuses it.', words);
        expect(hiddenResourceText(t, { label: 'Products', policyMethod: 'ProductPolicy::viewAny()' })).toEqual([
            'Products is hidden. ',
            ' refuses it.',
        ]);
    });
});
