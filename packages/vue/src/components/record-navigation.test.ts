// @vitest-environment jsdom
import type { RecordNavigation as Neighbours, Resource } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { screen, within } from '@testing-library/vue';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { h, type VNode } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { after } from '@/test/after';
import { page } from '@/test/page';
import RecordNavigation from '@/components/record-navigation.vue';
import SubNavigation from '@/components/sub-navigation.vue';
import { english } from '@/test/catalog';

const comments = { slug: 'comments', recordRouteKeyName: 'id' } as Resource;

function open(url: string, recordNavigation?: Neighbours | null, rescuedProps: string[] = []) {
    showPage(url, {
        panel: { path: '/admin', locale: 'en', catalogUrl: english, formattingLocale: 'en' },
        resource: comments,
        record: { id: 7 },
        recordNavigation,
    });
    page.rescuedProps = rescuedProps;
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
    page.rescuedProps = [];
    vi.restoreAllMocks();
});

// With the links, whose code loads on use.
async function draw(element: VNode) {
    const { container } = await render(() => element);
    await after(() => vi.dynamicImportSettled());
    return container;
}

const address = (name: string) => screen.getByRole('link', { name }).getAttribute('href');

it('links the records on each side, which keep the list, and says where this one stands', async () => {
    open(FROM_PENDING, among({}));
    const container = await draw(h(RecordNavigation, { resource: comments, page: 'edit' }));
    expect(address('Previous record')).toBe('/admin/comments/3/edit?list=tab%3Dpending');
    expect(address('Next record')).toBe('/admin/comments/12/edit?list=tab%3Dpending');
    expect(within(screen.getByRole('navigation', { name: 'Place in the list' })).getByText('2 of 1,430')).toBeDefined();
    expect((await axe.run(container)).violations).toEqual([]);
    // The group rounds the last of its parts, which a tooltip among them would be.
    expect([...screen.getByRole('group').querySelectorAll(':scope > [data-slot]')].at(-1)).toBe(
        screen.getByRole('link', { name: 'Next record' }),
    );
});

it('stays on View from a View page, and disables the side that the list ends at', async () => {
    open('/admin/comments/7?list=', among({ next: null, total: null }));
    await draw(h(RecordNavigation, { resource: comments, page: 'view' }));
    expect(address('Previous record')).toBe('/admin/comments/3?list=');
    expect(screen.getByRole('button', { name: 'Next record' }).getAttribute('aria-disabled')).toBe('true');
    expect(screen.getByText('2')).toBeDefined();
});

it('moves with K and J', async () => {
    open(FROM_PENDING, among({ previous: null }));
    await draw(h(RecordNavigation, { resource: comments, page: 'edit' }));
    await userEvent.keyboard('k');
    expect(visit).not.toHaveBeenCalled();
    await userEvent.keyboard('j');
    expect(visit).toHaveBeenCalledExactlyOnceWith('/admin/comments/12/edit?list=tab%3Dpending');
});

it('asks for the neighbours once the page shows', async () => {
    open(FROM_PENDING);
    await render(() => h(RecordNavigation, { resource: comments, page: 'edit' }));
    expect(reload.mock.calls[0][0]).toMatchObject({ only: ['recordNavigation'] });
});

it('shows nothing without a list, in a list of one, and for a resource without it', async () => {
    const nothing = async (resource: Resource) => {
        const container = await draw(h(RecordNavigation, { resource, page: 'edit' }));
        // What is empty is hidden.
        expect(container.querySelector(':not(:empty)')).toBeNull();
        cleanup();
    };
    open('/admin/comments/7/edit');
    await nothing(comments);
    open(FROM_PENDING, among({ previous: null, next: null, position: 1, total: 1 }));
    await nothing(comments);
    open(FROM_PENDING, null);
    await nothing(comments);
    // Its load failed, and the page rescued it.
    open(FROM_PENDING, undefined, ['recordNavigation']);
    await nothing(comments);
    open(FROM_PENDING);
    await nothing({ ...comments, withoutRecordNavigation: true });
    expect(reload).not.toHaveBeenCalled();
});

it("keeps the list on the record's other pages alone", async () => {
    open(FROM_PENDING);
    const items = [
        { label: 'View', url: '/admin/comments/7' },
        { label: 'Replies', url: '/admin/comments/7/replies' },
        { label: 'All comments', url: '/admin/comments' },
    ];
    await render(() => h(SubNavigation, { items }, () => 'The page'));
    const [view, replies, all] = screen.getAllByRole('tab').map((tab) => tab.getAttribute('href'));
    expect(view).toBe('/admin/comments/7?list=tab%3Dpending');
    expect(replies).toBe('/admin/comments/7/replies?list=tab%3Dpending');
    expect(all).toBe('/admin/comments');
});
