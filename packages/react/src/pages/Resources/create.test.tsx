// @vitest-environment jsdom
import type { SharedProps } from '@halogenhq/core';
import { describe, expect, it } from 'vitest';
import Create from '@/pages/Resources/Create';
import { catalogOf } from '@/test/catalog';

type LayoutArgs = Parameters<typeof Create.layout>[0];

describe('Create', () => {
    it('heads the page with the model label as the resource words it, in any language', () => {
        const props = {
            panel: {
                path: '/write',
                locale: 'vi',
                catalogUrl: catalogOf({ 'resources.pages.create.title': 'Tạo :label' }),
            },
            resource: {
                modelLabel: 'bài viết',
                navigationLabel: 'Bài của tôi',
                slug: 'drafts',
                breadcrumbs: [],
                form: { components: [] },
            },
            headerActions: [],
            actionStates: {},
        } as unknown as LayoutArgs & SharedProps;
        const [, layout] = Create.layout(props);
        expect(layout.title).toBe('Tạo bài viết');
    });
});
