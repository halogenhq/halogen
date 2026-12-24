// @vitest-environment jsdom
import type { ActivityChange, ActivityEntry } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { ActivityChanges, activityLabel, actorName } from '@/components/activity-timeline';
import { english } from '@/test/catalog';
import { translator } from '@halogenhq/core';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({
        url: '/admin/posts/4',
        props: { panel: { locale: 'en', catalogUrl: english, timezone: 'UTC' } },
    }),
}));

afterEach(cleanup);

const change = (props: Partial<ActivityChange>): ActivityChange => ({
    field: 'title',
    label: 'Title',
    old: null,
    new: null,
    ...props,
});

describe('ActivityChanges', () => {
    it('shows each field under its label, from its old value to its new one', async () => {
        await render(() => h(ActivityChanges, { changes: [change({ old: 'Draft', new: 'Final' })] }));
        expect(screen.getByText('Title')).toBeTruthy();
        expect(screen.getByText('Draft').closest('del')).toBeTruthy();
        expect(screen.getByText('Final').closest('ins')).toBeTruthy();
    });

    it('says only that a secret value changed', async () => {
        await render(() =>
            h(ActivityChanges, { changes: [change({ field: 'password', label: 'Password', masked: true })] }),
        );
        expect(screen.getByText('changed')).toBeTruthy();
        expect(screen.queryByText('Empty')).toBeNull();
    });

    it('keeps a long value behind "Show the change"', async () => {
        const body = 'word '.repeat(40).trim();
        await render(() =>
            h(ActivityChanges, { changes: [change({ field: 'body', label: 'Body', old: body, new: `${body}!` })] }),
        );
        expect(screen.queryByText(`${body}!`)).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Show the change' }));
        expect(screen.getByText(`${body}!`)).toBeTruthy();
    });
});

describe('activityLabel', () => {
    it("counts a bulk run's records", () => {
        const t = translator({ panel: { locale: 'en', catalogUrl: english } as never });
        const entry = { label: 'Publish', batchSize: 3 } as ActivityEntry;
        expect(activityLabel(entry, t)).toBe('Publish on 3 records');
        expect(activityLabel({ ...entry, batchSize: undefined }, t)).toBe('Publish');
    });
});

describe('actorName', () => {
    it('names the client that acted as the actor', () => {
        const t = translator({ panel: { locale: 'en', catalogUrl: english } as never });
        const entry = { actor: { name: 'Minh Nguyen' } } as ActivityEntry;
        expect(actorName(entry, t)).toBe('Minh Nguyen');
        expect(actorName({ ...entry, origin: { kind: 'mcp', client: 'Claude' } }, t)).toBe('Minh Nguyen via Claude');
        expect(actorName({ ...entry, origin: { kind: 'api', client: 'Zapier' } }, t)).toBe('Minh Nguyen via the API');
        expect(actorName({ ...entry, origin: { kind: 'assistant' } }, t)).toBe('Minh Nguyen via the assistant');
    });
});
