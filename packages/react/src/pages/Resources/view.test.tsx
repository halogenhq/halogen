// @vitest-environment jsdom
import type { SharedProps } from '@halogenhq/core';
import { act, render, screen } from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';
import View from '@/pages/Resources/View';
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
vi.mock('@/components/record-view', () => ({
    RecordView: ({ after }: { after: ReactNode }) => (
        <>
            <p>The record</p>
            {after}
        </>
    ),
}));
vi.mock('@/components/activity-timeline', () => ({ ActivitySection: () => <h2>Activity</h2> }));

type LayoutArgs = Parameters<typeof View.layout>[0];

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
        } as unknown as LayoutArgs & SharedProps;
        const [, layout] = View.layout(props);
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
        } as unknown as ComponentProps<typeof View>;
        await act(async () => render(<View {...props} />));
        expect(screen.getByText('The record')).toBeTruthy();
        expect(screen.queryByRole('heading', { name: 'Activity' })).toBeNull();
        await act(async () => code.resolve());
        expect(screen.getByRole('heading', { name: 'Activity' })).toBeTruthy();
    });
});
