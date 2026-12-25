// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { describe, expect, it, vi } from 'vitest';
import { h, type SetupContext } from 'vue';
import { render } from '@/test/draw';
import { after } from '@/test/after';
import { layoutOf } from '@/test/layout';
import View from '@/pages/Resources/View.vue';
import { english } from '@/test/catalog';

const code = vi.hoisted(() => {
    let resolve = () => {};
    const promise = new Promise<void>((done) => (resolve = done));
    return { promise, resolve: () => resolve() };
});

vi.mock('@/components/form/form-chunks', async (original) => ({
    ...(await original<typeof import('@/components/form/form-chunks')>()),
    preload: () => code.promise,
}));
vi.mock('@/components/record-view.vue', () => ({
    default: (_: object, { slots }: SetupContext) => [h('p', 'The record'), slots.after?.()],
}));
vi.mock('@/components/activity-timeline', () => ({ ActivitySection: () => h('h2', 'Activity') }));

describe('View', () => {
    it("heads the page with the record's title, which the breadcrumbs follow with View", () => {
        const props = {
            panel: { path: '/admin', locale: 'en', catalogUrl: english },
            resource: {
                form: { components: [] },
                slug: 'posts',
                navigationLabel: 'Posts',
                recordTitleAttribute: 'title',
                breadcrumbs: [],
            },
            record: { id: 1, title: 'Rust 1.92 in practice' },
            headerActions: [],
            actionStates: {},
        };
        const layout = layoutOf(View, props);
        expect(layout.title).toBe('Rust 1.92 in practice');
        expect(layout.breadcrumbs?.map((crumb) => crumb.title)).toEqual(['Posts', 'Rust 1.92 in practice', 'View']);
    });

    it("shows the activity once the record's code has arrived, which would push it down the page", async () => {
        const props = {
            resource: { slug: 'issues', form: { components: [] } },
            record: { id: 6 },
            relationManagers: [],
            headerWidgets: [],
            footerWidgets: [],
            hasActivity: true,
        } as unknown as InstanceType<typeof View>['$props'];
        await render(() => h(View, props));
        expect(screen.getByText('The record')).toBeTruthy();
        expect(screen.queryByRole('heading', { name: 'Activity' })).toBeNull();
        await after(() => code.resolve());
        expect(await screen.findByRole('heading', { name: 'Activity' })).toBeTruthy();
    });
});
