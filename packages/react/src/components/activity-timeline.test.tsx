// @vitest-environment jsdom
import type { ActivityChange, ActivityEntry } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { ActivityChanges, activityLabel } from '@/components/activity-timeline';
import { translator } from '@halogenhq/core';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ url: '/admin/posts/4', props: { panel: { locale: 'en', timezone: 'UTC' }, translations } }),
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
    it('shows each field under its label, from its old value to its new one', () => {
        render(<ActivityChanges changes={[change({ old: 'Draft', new: 'Final' })]} />);
        expect(screen.getByText('Title')).toBeTruthy();
        expect(screen.getByText('Draft').closest('del')).toBeTruthy();
        expect(screen.getByText('Final').closest('ins')).toBeTruthy();
    });

    it('says only that a secret value changed', () => {
        render(<ActivityChanges changes={[change({ field: 'password', label: 'Password', masked: true })]} />);
        expect(screen.getByText('changed')).toBeTruthy();
        expect(screen.queryByText('Empty')).toBeNull();
    });

    it('keeps a long value behind "Show the change"', () => {
        const body = 'word '.repeat(40).trim();
        render(<ActivityChanges changes={[change({ field: 'body', label: 'Body', old: body, new: `${body}!` })]} />);
        expect(screen.queryByText(`${body}!`)).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Show the change' }));
        expect(screen.getByText(`${body}!`)).toBeTruthy();
    });
});

describe('activityLabel', () => {
    it("counts a bulk run's records", () => {
        const t = translator({ panel: { locale: 'en' } as never, translations });
        const entry = { label: 'Publish', batchSize: 3 } as ActivityEntry;
        expect(activityLabel(entry, t)).toBe('Publish on 3 records');
        expect(activityLabel({ ...entry, batchSize: undefined }, t)).toBe('Publish');
    });
});
