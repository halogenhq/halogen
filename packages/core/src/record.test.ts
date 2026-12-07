import { describe, expect, it } from 'vitest';
import {
    RECORD_TITLE,
    breadcrumbItems,
    openedRecordModal,
    recordModalUrl,
    recordTitle,
    withHeading,
    withoutRecordModal,
} from './record';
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

describe('recordModalUrl', () => {
    it('opens the modal on a record or a new one, keeping the list query', () => {
        expect(recordModalUrl('/admin/tags?search=rust&create=1', 'a b')).toBe('/admin/tags?search=rust&edit=a+b');
        expect(recordModalUrl('https://forge.test/admin/tags?edit=4')).toBe('https://forge.test/admin/tags?create=1');
    });

    it('reads and drops what the URL opens', () => {
        expect(openedRecordModal('/admin/tags?edit=a+b')).toBe('a b');
        expect(openedRecordModal('/admin/tags?create=1')).toBeNull();
        expect(openedRecordModal('/admin/tags?page=2')).toBeUndefined();
        expect(withoutRecordModal('/admin/tags?page=2&edit=4')).toBe('/admin/tags?page=2');
    });
});

describe('withHeading', () => {
    const layout = {
        title: 'Posts',
        breadcrumbs: [{ title: 'Website', href: '/admin/website' }, { title: 'Posts' }],
    };

    it('keeps the layout without a heading', () => {
        expect(withHeading(layout, undefined)).toBe(layout);
        expect(withHeading(layout, {})).toEqual(layout);
    });

    it('sets each part that the heading sets', () => {
        expect(
            withHeading(layout, { heading: 'The newsroom', subheading: 'Drafts first', breadcrumb: 'All posts' }),
        ).toEqual({
            title: 'Posts',
            heading: 'The newsroom',
            description: 'Drafts first',
            breadcrumbs: [{ title: 'Website', href: '/admin/website' }, { title: 'All posts' }],
        });
        expect(withHeading({ title: 'Posts' }, { title: 'Archived posts', breadcrumb: 'Archive' })).toEqual({
            title: 'Archived posts',
            breadcrumbs: [{ title: 'Archive' }],
        });
    });
});
