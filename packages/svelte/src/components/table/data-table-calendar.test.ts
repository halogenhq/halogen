// @vitest-environment jsdom
import type { RecordAbility, Resource } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import { act, box, cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DataTable from '@/components/table/data-table.svelte';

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

async function renderCalendar(
    view: string | undefined,
    width: number,
    color?: string,
    can: RecordAbility[] = ['view'],
) {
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
    const shown = box(view);
    await render(() =>
        part(DataTable, {
            resource,
            url: `/admin/meetups?calendar=${view}`,
            records: { data: meetups, per_page: 10, total: 2 } as never,
            can: { '1': can, '2': can },
            bulkActions: { '1': ['delete'], '2': ['delete'] },
            query: {
                search: null,
                searchColumns: {},
                sort: [],
                group: null,
                perPage: 10,
                filters: {},
                layout: 'calendar',
                calendar: shown.current,
                date: shown.current === 'week' ? '2026-12-30' : '2026-12-01',
            } as never,
        }),
    );
    return shown;
}

describe('DataTableCalendar', () => {
    it("draws the events and a narrow month's dots in the calendar's colour, the primary unless it has one", async () => {
        const event = async () => (await screen.findByText('Async Rust in anger')).closest('[data-event]')!;
        await renderCalendar('month', 1100);
        expect((await event()).className).toContain('color-primary');
        cleanup();
        await renderCalendar('month', 1100, 'custom:chlorine');
        expect((await event()).className).toContain('custom-color-chlorine');
        cleanup();
        await renderCalendar('month', 366, 'custom:chlorine');
        const day = await screen.findByRole('link', { name: /December 31, 2026/ });
        expect(day.querySelector('[data-dot]')!.className).toContain('custom-color-chlorine');
    });

    it('keeps the text of an event that the keyboard moves, through a cancel and another view', async () => {
        const shown = await renderCalendar('week', 1100, undefined, ['view', 'update']);
        const event = async () =>
            (await screen.findByText('Async Rust in anger')).closest<HTMLElement>('[data-event]')!;
        const press = async (key: string) => fireEvent.keyDown(await event(), { key });
        const hour = async () => textOf(await event());
        const at = await hour();
        expect(at).toBe('6:00 – 9:00pmAsync Rust in anger');
        await press(' ');
        await press('ArrowDown');
        await waitFor(async () => expect(await hour()).toBe('6:15 – 9:15pmAsync Rust in anger'));
        await press('Escape');
        await waitFor(async () => expect(await hour()).toBe(at));
        await act(() => (shown.current = 'agenda'));
        expect(await hour()).toContain('Async Rust in anger');
    });
});
