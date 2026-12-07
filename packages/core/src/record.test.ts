import { describe, expect, it } from 'vitest';
import { breadcrumbItems } from './record';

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
