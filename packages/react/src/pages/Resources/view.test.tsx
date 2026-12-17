// @vitest-environment jsdom
import type { SharedProps } from '@halogenhq/core';
import { describe, expect, it } from 'vitest';
import View from '@/pages/Resources/View';
import { english } from '@/test/catalog';

type LayoutArgs = Parameters<typeof View.layout>[0];

describe('View', () => {
    it("heads the page with the record's title, which the breadcrumbs follow with View", () => {
        const props = {
            panel: { path: '/admin', locale: 'en', catalogUrl: english },
            resource: {
                slug: 'posts',
                navigationLabel: 'Posts',
                recordTitleAttribute: 'title',
                breadcrumbs: [],
            },
            record: { id: 1, title: 'Rust 1.92 in practice' },
            headerActions: [],
            actionStates: {},
        } as unknown as LayoutArgs & SharedProps;
        const [, layout] = View.layout(props);
        expect(layout.title).toBe('Rust 1.92 in practice');
        expect(layout.breadcrumbs?.map((crumb) => crumb.title)).toEqual(['Posts', 'Rust 1.92 in practice', 'View']);
    });
});
