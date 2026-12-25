// @vitest-environment jsdom
import type { Resource } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup, render, showPage } from '@/test/draw';
import { h } from 'vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { DataTable } from '@/components/table/data-table';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const meetups = [
    { id: 1, title: 'Async Rust in anger', starts_at: '2026-12-30T18:00:00Z', ends_at: '2026-12-30T21:00:00Z' },
    { id: 2, title: 'WebAssembly', starts_at: '2026-12-30T22:00:00Z', ends_at: '2026-12-31T01:00:00Z' },
];

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin' } });
});

type Shown = { color?: string; date?: string };

async function renderCalendar(view: string, width: number, { color, date = '2026-12-01' }: Shown = {}) {
    vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(width);
    const resource = {
        version: 1,
        slug: 'meetups',
        modelLabel: 'meetup',
        pluralModelLabel: 'meetups',
        navigationLabel: 'Meetups',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        table: {
            calendar: { start: 'starts_at', end: 'ends_at', color },
            // Cards at every width, as on a phone, for the layouts that show them.
            columnsLayout: [{ type: 'column', name: 'title' }],
            columns: [{ component: 'TextColumn', name: 'title', label: 'Title', sortable: false, toggleable: false }],
            filters: [],
            filtersLayout: 'dropdown',
            recordActions: [],
            toolbarActions: [{ name: 'delete', label: 'Delete', requiresConfirmation: true }],
            headerActions: [],
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
        },
    } as unknown as Resource;
    await render(() =>
        h(DataTable, {
            resource,
            url: `/admin/meetups?calendar=${view}`,
            records: { data: meetups, per_page: 10, total: 2 } as never,
            can: { '1': ['view', 'update'], '2': ['view'] },
            recordVersions: { '1': 'one' },
            bulkActions: { '1': ['delete'], '2': ['delete'] },
            query: {
                search: null,
                searchColumns: {},
                sort: [],
                group: null,
                perPage: 10,
                filters: {},
                layout: 'calendar',
                calendar: view,
                date,
            } as never,
        }),
    );
}

describe('DataTableCalendar', () => {
    it("shows an event's hour over its title where the month has the room", async () => {
        await renderCalendar('month', 1100);
        expect((await screen.findByText('Async Rust in anger')).className).toContain('whitespace-normal');
        expect(screen.getByText('6:00pm')).toBeTruthy();
    });

    it("draws the events and a narrow month's dots in the calendar's colour, the primary unless it has one", async () => {
        const event = async () => (await screen.findByText('Async Rust in anger')).closest('[data-event]')!;
        await renderCalendar('month', 1100);
        expect((await event()).className).toContain('color-primary');
        cleanup();
        await renderCalendar('month', 1100, { color: 'custom:chlorine' });
        expect((await event()).className).toContain('custom-color-chlorine');
        cleanup();
        await renderCalendar('month', 366, { color: 'custom:chlorine' });
        const day = await screen.findByRole('link', { name: /December 31, 2026/ });
        expect(day.querySelector('[data-dot]')!.className).toContain('custom-color-chlorine');
    });

    it("marks a narrow month's days, and a press opens the day in the agenda", async () => {
        const get = vi.spyOn(router, 'get').mockImplementation(() => {});
        await renderCalendar('month', 366);
        const day = await screen.findByRole('link', {
            name: 'Show December 30, 2026: Async Rust in anger, WebAssembly',
        });
        expect(day.querySelectorAll('[data-dot]')).toHaveLength(2);
        expect(
            screen.getByRole('link', { name: 'Show December 31, 2026: WebAssembly' }).querySelectorAll('[data-dot]'),
        ).toHaveLength(1);
        expect(screen.queryByText('Async Rust in anger')).toBeNull();
        await fireEvent.click(day);
        expect(get.mock.lastCall?.[1]).toMatchObject({ calendar: 'agenda', date: '2026-12-30' });
    });

    it('offers no selection, which no event takes', async () => {
        await renderCalendar('agenda', 366);
        await screen.findByText('Async Rust in anger');
        expect(screen.queryByText('Select page')).toBeNull();
    });

    it('heads each day of the agenda with its number, its month and its weekday', async () => {
        await renderCalendar('agenda', 1100);
        expect((await screen.findAllByText('Wednesday')).length).toBeGreaterThan(0);
        expect(screen.getAllByText('Dec 2026').length).toBeGreaterThan(0);
        expect(screen.getByText('30')).toBeTruthy();
    });

    it('draws an event at each place that the arrows move it to, and back where it was on Escape', async () => {
        await renderCalendar('week', 1100, { date: '2026-12-30' });
        const event = async () => (await screen.findByText('Async Rust in anger')).closest('[data-event]')!;
        const hours = async () => (await event()).textContent;
        expect(await hours()).toMatch(/^6:00\s–\s9:00pm/);
        await fireEvent.keyDown(await event(), { key: ' ' });
        await fireEvent.keyDown(document.body, { key: 'ArrowDown' });
        await vi.waitFor(async () => expect(await hours()).toMatch(/^6:15\s–\s9:15pm/));
        await fireEvent.keyDown(document.body, { key: 'ArrowDown' });
        await vi.waitFor(async () => expect(await hours()).toMatch(/^6:30\s–\s9:30pm/));
        // It crosses midnight, so each of its two days draws it.
        expect(screen.getAllByText('WebAssembly')).toHaveLength(2);
        await fireEvent.keyDown(document.body, { key: 'Escape' });
        await vi.waitFor(async () => expect(await hours()).toMatch(/^6:00\s–\s9:00pm/));
    });
});
