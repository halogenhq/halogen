// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import Create from '@/pages/Resources/Create.vue';
import { catalogOf } from '@/test/catalog';
import { layoutOf } from '@/test/layout';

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
        };
        expect(layoutOf(Create, props).title).toBe('Tạo bài viết');
    });
});
