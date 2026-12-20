// @vitest-environment jsdom
import type { RecordNavigation as Neighbours, Resource } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { RecordNavigation } from '@/components/record-navigation';
import { SubNavigation } from '@/components/sub-navigation';
import { english } from '@/test/catalog';

const comments = { slug: 'comments', recordRouteKeyName: 'id' } as Resource;

function open(url: string, recordNavigation?: Neighbours | null) {
    vi.mocked(usePage).mockReturnValue({
        url,
        props: {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, formattingLocale: 'en' },
            resource: comments,
            record: { id: 7 },
            recordNavigation,
        },
    } as unknown as ReturnType<typeof usePage>);
}

const FROM_PENDING = '/admin/comments/7/edit?list=tab%3Dpending';
const among = (neighbours: Partial<Neighbours>) => ({
    previous: '3',
    next: '12',
    position: 2,
    total: 1430,
    ...neighbours,
});

let visit: ReturnType<typeof vi.spyOn>;
let reload: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const address = (name: string) => screen.getByRole('link', { name }).getAttribute('href');

it('links the records on each side, which keep the list, and says where this one stands', async () => {
    open(FROM_PENDING, among({}));
    const { container } = render(<RecordNavigation resource={comments} page="edit" />);
    expect(address('Previous record')).toBe('/admin/comments/3/edit?list=tab%3Dpending');
    expect(address('Next record')).toBe('/admin/comments/12/edit?list=tab%3Dpending');
    expect(within(screen.getByRole('navigation', { name: 'Place in the list' })).getByText('2 of 1,430')).toBeDefined();
    expect((await axe.run(container)).violations).toEqual([]);
});

it('stays on View from a View page, and disables the side that the list ends at', () => {
    open('/admin/comments/7?list=', among({ next: null, total: null }));
    render(<RecordNavigation resource={comments} page="view" />);
    expect(address('Previous record')).toBe('/admin/comments/3?list=');
    expect(screen.getByRole('button', { name: 'Next record' }).getAttribute('aria-disabled')).toBe('true');
    expect(screen.getByText('2')).toBeDefined();
});

it('moves with K and J', async () => {
    open(FROM_PENDING, among({ previous: null }));
    render(<RecordNavigation resource={comments} page="edit" />);
    await userEvent.keyboard('k');
    expect(visit).not.toHaveBeenCalled();
    await userEvent.keyboard('j');
    expect(visit).toHaveBeenCalledExactlyOnceWith('/admin/comments/12/edit?list=tab%3Dpending');
});

it('asks for the neighbours once the page shows', () => {
    open(FROM_PENDING);
    render(<RecordNavigation resource={comments} page="edit" />);
    expect(reload.mock.calls[0][0]).toMatchObject({ only: ['recordNavigation'] });
});

it('shows nothing without a list, in a list of one, and for a resource without it', () => {
    const nothing = (resource: Resource) => {
        const { container } = render(<RecordNavigation resource={resource} page="edit" />);
        expect(container.textContent).toBe('');
        cleanup();
    };
    open('/admin/comments/7/edit');
    nothing(comments);
    open(FROM_PENDING, among({ previous: null, next: null, position: 1, total: 1 }));
    nothing(comments);
    open(FROM_PENDING, null);
    nothing(comments);
    open(FROM_PENDING);
    nothing({ ...comments, withoutRecordNavigation: true });
    expect(reload).not.toHaveBeenCalled();
});

it("keeps the list on the record's other pages alone", () => {
    open(FROM_PENDING);
    const items = [
        { label: 'View', url: '/admin/comments/7' },
        { label: 'Replies', url: '/admin/comments/7/replies' },
        { label: 'All comments', url: '/admin/comments' },
    ];
    render(<SubNavigation items={items}>The page</SubNavigation>);
    const [view, replies, all] = screen.getAllByRole('tab').map((tab) => tab.getAttribute('href'));
    expect(view).toBe('/admin/comments/7?list=tab%3Dpending');
    expect(replies).toBe('/admin/comments/7/replies?list=tab%3Dpending');
    expect(all).toBe('/admin/comments');
});
