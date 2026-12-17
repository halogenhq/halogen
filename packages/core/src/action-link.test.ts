import { describe, expect, it } from 'vitest';
import { actionLink, withoutActionLink } from './action-link';

const at = (address: string) => new URL(address, 'https://example.com');

describe('actionLink', () => {
    it('reads the action and what it runs on', () => {
        expect(actionLink(at('/admin/posts?action=publish&record=12'))).toEqual({
            action: 'publish',
            record: '12',
            records: [],
            version: undefined,
            versions: {},
        });
        expect(actionLink(at('/admin/comments?action=approve-selected&records%5B%5D=1&records[]=a%2Fb'))).toMatchObject(
            { record: null, records: ['1', 'a/b'] },
        );
        expect(actionLink(at('/admin/settings?action=purge-cache'))).toMatchObject({ record: null, records: [] });
    });

    it('reads the versions that the run sends', () => {
        expect(actionLink(at('/admin/posts?action=publish&record=12&version=3'))?.version).toBe('3');
        expect(
            actionLink(
                at('/admin/posts?action=publish-selected&records[]=1&records[]=a]b&versions[1]=3&versions[a]b]=x'),
            ),
        ).toMatchObject({ records: ['1', 'a]b'], versions: { 1: '3', 'a]b': 'x' } });
    });

    it('is none without an action', () => {
        expect(actionLink(at('/admin/posts?record=12'))).toBeNull();
        expect(actionLink(at('/admin/posts?action='))).toBeNull();
    });
});

describe('withoutActionLink', () => {
    it("keeps the rest of the page's address", () => {
        expect(
            withoutActionLink(
                at(
                    '/admin/posts?tab=pending&action=publish-selected&records[]=1&records[]=2&versions[1]=3&page=2#list',
                ),
            ),
        ).toBe('/admin/posts?tab=pending&page=2#list');
        expect(withoutActionLink(at('/admin/posts?action=publish&record=12&version=3'))).toBe('/admin/posts');
    });
});
