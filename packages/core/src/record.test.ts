import { describe, expect, it } from 'vitest';
import { RECORD_TITLE, breadcrumbItems, recordTitle } from './record';
import type { Resource } from './schema.gen';

describe('breadcrumbItems', () => {
    it('links each page that the user may open', () => {
        expect(
            breadcrumbItems([
                { title: 'Meetups', url: 'https://forge.test/admin/meetups' },
                { title: 'Rust Hanoi #12', url: null },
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

describe('recordTitle', () => {
    const resource = { recordRouteKeyName: 'id', recordTitleAttribute: 'title' } as Resource;

    it('prefers the title that the resource gives the record', () => {
        const record = { id: 7, title: 'Hello', [RECORD_TITLE]: 'Comment by Lan on Hello' };
        expect(recordTitle(resource, record)).toBe('Comment by Lan on Hello');
    });

    it('falls back to the title attribute, then the route key', () => {
        expect(recordTitle(resource, { id: 7, title: 'Hello' })).toBe('Hello');
        expect(recordTitle({ ...resource, recordTitleAttribute: null }, { id: 7 })).toBe('7');
    });
});
