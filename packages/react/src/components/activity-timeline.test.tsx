// @vitest-environment jsdom
import type { ActivityChange } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ActivityChanges } from '@/components/activity-timeline';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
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
