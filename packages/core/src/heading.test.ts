import { describe, expect, it } from 'vitest';
import { withHeading } from './heading';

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
            withHeading(layout, {
                heading: 'The newsroom',
                subheading: 'Drafts first',
                breadcrumb: 'All posts',
            }),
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

    it("keeps the page's own heading, unless the title is the host's", () => {
        const edit = { title: 'Edit Hello', heading: 'Hello' };
        expect(withHeading(edit, { subheading: 'Drafts first' }).heading).toBe('Hello');
        expect(withHeading(edit, { title: 'Rework Hello' }).heading).toBeUndefined();
    });
});
