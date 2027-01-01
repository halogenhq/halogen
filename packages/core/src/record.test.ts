// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import {
    breadcrumbItems,
    cellState,
    entryValue,
    inCurrency,
    listUrl,
    ownCurrency,
    recordTitle,
    rowTarget,
    createPageProps,
} from './record';
import type { Resource } from './contract.gen';

describe('breadcrumbItems', () => {
    it('links each page that the user may open', () => {
        expect(
            breadcrumbItems([
                { title: 'Meetups', url: 'https://forge.test/admin/meetups' },
                { title: 'Rust Hanoi #12' },
                { title: 'Agenda' },
            ]),
        ).toEqual([
            { title: 'Meetups', href: 'https://forge.test/admin/meetups' },
            { title: 'Rust Hanoi #12', href: undefined },
            { title: 'Agenda', href: undefined },
        ]);
    });

    it('is empty for a resource outside a parent record', () => {
        expect(breadcrumbItems(undefined)).toEqual([]);
        expect(breadcrumbItems(null)).toEqual([]);
    });
});

describe('listUrl', () => {
    it("is the resource's own address, or its lens's", () => {
        const resource = { slug: 'website/redirects' } as Resource;
        expect(listUrl('/admin', resource)).toBe('/admin/website/redirects');
        expect(listUrl('/admin', { ...resource, lens: 'never-hit' })).toBe('/admin/website/redirects/lenses/never-hit');
    });
});

describe('recordTitle', () => {
    const resource = { recordRouteKeyName: 'id', recordTitleAttribute: 'title' } as Resource;

    it('prefers the title that the resource gives the record', () => {
        const record = { id: 7, title: 'Hello', $title: 'Comment by Lan on Hello' };
        expect(recordTitle(resource, record)).toBe('Comment by Lan on Hello');
    });

    it('falls back to the title attribute, then the route key', () => {
        expect(recordTitle(resource, { id: 7, title: 'Hello' })).toBe('Hello');
        expect(recordTitle({ ...resource, recordTitleAttribute: undefined }, { id: 7 })).toBe('7');
        expect(recordTitle(resource, { id: 7 })).toBe('7');
        expect(recordTitle(resource, { id: 7, title: null })).toBe('');
    });
});

describe('cellState', () => {
    it("reads a row's cell under `$cells`, and none for a cell that the columns' closures left alone", () => {
        const record = { id: 7, $cells: { status: { tooltip: 'Waits for review' } } };
        expect(cellState(record, 'status')).toEqual({ tooltip: 'Waits for review' });
        expect(cellState(record, 'title')).toBeUndefined();
        expect(cellState({ id: 8 }, 'status')).toBeUndefined();
    });
});

describe('entryValue', () => {
    it("shows the HTML of a text entry beside its field, and the record's value for any other", () => {
        const html = { component: 'TextEntry', name: 'care', label: 'Care', html: true } as const;
        const record = { care: 'Wash *cold*', $html: { care: 'Wash <em>cold</em>' } };
        expect(entryValue(record, html)).toBe('Wash <em>cold</em>');
        expect(entryValue(record, { ...html, html: undefined })).toBe('Wash *cold*');
        expect(entryValue({ care: '<p>Cold</p>' }, html)).toBe('<p>Cold</p>');
        expect(entryValue(undefined, html)).toBeUndefined();
    });
});

describe('inCurrency', () => {
    it("shows an amount in the record's own currency, which wins over the declared one", () => {
        const values = { fee: 500, $currencies: { fee: 'JPY' } };
        const fee = { name: 'fee', numeric: { currency: 'EUR', divideBy: 100 } };
        expect(inCurrency(fee, ownCurrency(values, 'fee')).numeric).toEqual({ currency: 'JPY', divideBy: 100 });
        expect(inCurrency(fee, ownCurrency(values, 'deposit'))).toBe(fee);
        expect(inCurrency(fee, ownCurrency(undefined, 'fee'))).toBe(fee);
    });
});

describe('rowTarget', () => {
    const resource = { slug: 'posts', recordRouteKeyName: 'id', table: {} } as Resource;
    const record = { id: 7, title: 'Hello' };
    const target = (options: Partial<Parameters<typeof rowTarget>[0]>) =>
        rowTarget({ resource, record, base: '/admin/posts', panelPath: '/admin', recordUrls: {}, can: {}, ...options });

    it("leads to the record's edit page, or its View page when the user may only view it", () => {
        expect(target({ can: { '7': ['view', 'update'] } })).toEqual({
            url: '/admin/posts/7/edit',
            cacheTags: ['halogen:posts', 'halogen:posts:7'],
        });
        expect(target({ can: { '7': ['view'] } })?.url).toBe('/admin/posts/7');
        expect(target({})).toBeNull();
    });

    it("leads where the table's record URL says, unless it is unsafe or none", () => {
        expect(target({ recordUrls: { '7': '/blog/hello' } })?.url).toBe('/blog/hello');
        expect(target({ recordUrls: { '7': 'javascript:alert(1)' }, can: { '7': ['update'] } })).toBeNull();
        expect(target({ recordUrls: { '7': null }, can: { '7': ['update'] } })).toBeNull();
    });

    it('carries the list to a page of the record', () => {
        const can = { '7': ['view' as const, 'update' as const] };
        expect(target({ can, list: 'tab=ready' })).toEqual({
            url: '/admin/posts/7/edit?list=tab%3Dready',
            cacheTags: ['halogen:posts', 'halogen:posts:7'],
        });
        expect(target({ can: { '7': ['view'] }, list: '' })?.url).toBe('/admin/posts/7?list=');
        expect(target({ recordUrls: { '7': '/admin/posts/7' }, list: '' })?.url).toBe('/admin/posts/7?list=');
        expect(target({ recordUrls: { '7': '/blog/hello' }, list: 'tab=ready' })?.url).toBe('/blog/hello');
    });

    it("opens a simple resource's modal through a partial reload", () => {
        const editInModal = { url: () => '/admin/posts?edit=7', only: ['recordModal'] };
        expect(target({ can: { '7': ['update'] }, editInModal })).toEqual({
            url: '/admin/posts?edit=7',
            cacheTags: [],
            only: ['recordModal'],
        });
    });

    it('leads nowhere from a table whose rows do something else, but in a widget of it', () => {
        const can = { '7': ['update' as const] };
        const selecting = { ...resource, table: { recordClick: 'select' } } as Resource;
        expect(target({ resource: selecting, can })).toBeNull();
        expect(target({ resource: selecting, can, embedded: 'page' })?.url).toBe('/admin/posts/7/edit');
    });

    it("leads from a relation manager's rows where the table's record URL says alone", () => {
        const can = { '7': ['update' as const] };
        expect(target({ can, embedded: 'action' })).toBeNull();
        expect(target({ can, embedded: 'action', recordUrls: { '7': '/blog/hello' } })?.url).toBe('/blog/hello');
    });
});

it('draws the Create page before its answer from the page before it, without an action', () => {
    const resource = { slug: 'posts' };
    const page = { resource, headerActions: [{}], records: [] } as unknown as Parameters<typeof createPageProps>[0];
    const shared = { panel: { path: '/admin' } } as unknown as Parameters<typeof createPageProps>[1];
    expect(createPageProps(page, shared)).toEqual({
        ...shared,
        resource,
        formActions: {},
        headerActions: [],
        actionStates: {},
    });
});
