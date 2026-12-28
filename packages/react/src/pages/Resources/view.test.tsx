// @vitest-environment jsdom
import { act, render, screen } from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';
import View from '@/pages/Resources/View';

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

describe('View', () => {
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
