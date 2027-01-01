// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { calendarOptions } from './calendar-look';
import { calendarRows, selectedSlot } from './calendar-rows';
import type { Calendar, Resource } from './contract.gen';

afterEach(() => vi.restoreAllMocks());

const calendar: Calendar = { start: 'starts_at', end: 'ends_at' };
const row = {
    key: '1',
    record: { id: 1, name: 'Async Rust', starts_at: '2026-12-30T18:00:00Z', ends_at: '2026-12-30T21:00:00Z' },
    clicks: false,
};
const place = { view: 'week', timed: true, rtl: false, days: null } as const;
const setup = (changes: Partial<Calendar> = {}, recordClick?: string, writable = ['starts_at', 'ends_at']) =>
    calendarRows<typeof row>({
        calendar: { ...calendar, ...changes },
        resource: {
            slug: 'meetups',
            modelLabel: 'meetup',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'name',
            table: { recordClick },
        } as unknown as Resource,
        base: '/admin/meetups',
        panelPath: '/admin',
        can: { '1': ['view'] },
        recordUrls: {},
        list: undefined,
        zone: 'UTC',
        edit: (_, column) =>
            writable.includes(column)
                ? ({ url: `/admin/meetups/1/columns/${column}`, version: () => '"v7"' } as never)
                : null,
    });
const press = (key: string, options: KeyboardEventInit = {}) =>
    new KeyboardEvent('keydown', { key, cancelable: true, ...options });

describe("a calendar's records", () => {
    it('draw as events that lead to their pages and move where the user may write', () => {
        expect(setup().events([row], null)).toEqual([
            {
                id: '1',
                title: 'Async Rust',
                start: '2026-12-30T18:00:00Z',
                end: '2026-12-30T21:00:00Z',
                allDay: false,
                url: '/admin/meetups/1',
                interactive: true,
                startEditable: true,
                durationEditable: true,
                extendedProps: {},
            },
        ]);
        const fixed = { startEditable: false, durationEditable: false };
        expect(setup({}, undefined, []).events([row], null)[0]).toMatchObject(fixed);
        expect(setup({ withoutMoves: true }).events([row], null)[0]).toMatchObject(fixed);
        expect(setup().events([{ ...row, record: { id: 1 } as never }], null)).toEqual([]);
    });

    it('end a run of days on the day after its last, and stand where the user holds them', () => {
        const days = { ...row, record: { ...row.record, starts_at: '2026-12-30', ends_at: '2026-12-31' } };
        const [event] = setup({ withoutTime: true }).events([days], null);
        expect(event).toMatchObject({ allDay: true, end: '2027-01-01' });
        const to = { start: '2026-12-31T18:00:00Z', end: '2026-12-31T21:00:00Z' };
        expect(setup().events([row], { key: '1', from: to, to })[0]).toMatchObject(to);
    });

    it('stand on the days that they take', () => {
        expect(setup().rowsOn([row], new Date('2026-12-30T00:00:00Z'))).toEqual([row]);
        expect(setup().rowsOn([row], new Date('2026-12-31T00:00:00Z'))).toEqual([]);
    });

    it('take the color that the calendar gives them, or its own', () => {
        const colored = { ...row, record: { ...row.record, $layoutColor: 'danger' } };
        const rows = setup({ color: 'info' });
        expect(rows.dotColors([colored, row, row, row])).toEqual(['danger', 'info', 'info']);
        expect(setup().dotColors([row])).toEqual(['primary']);

        const look = calendarOptions('agenda', { timed: false, narrow: false, color: 'info' });
        const [own, plain] = rows.events([colored, row], null).map((event) => ({ event }));
        expect(look.blockEventClass(own)).toContain('color-danger');
        expect(look.blockEventClass(own)).not.toContain('color-info');
        expect(look.blockEventClass(plain)).toContain('color-info');
        expect(look.listItemEventBeforeClass(own)).toContain('color-danger');
        expect(look.listItemEventBeforeClass(plain)).toContain('color-info');
    });

    it('write where the user moves them, with the version and the row at once', () => {
        const to = { start: '2026-12-31T18:00:00Z', end: '2026-12-31T21:00:00Z' };
        const write = setup().writeTo(row, to)!;
        expect(write).toMatchObject({ method: 'patch', url: '/admin/meetups/1/columns/starts_at' });
        expect(write.data()).toEqual({ value: to.start, end: to.end });
        expect(write.version?.()).toBe('"v7"');
        expect(write.optimistic({ records: { data: [row.record] } } as never)).toMatchObject({
            records: { data: [{ id: 1, starts_at: to.start, ends_at: to.end }] },
        });
        expect(setup({}, undefined, []).writeTo(row, to)).toBeNull();
        expect(setup().writeTo(row, { start: row.record.starts_at, end: row.record.ends_at })).toBeNull();
    });

    it('keep the start of a record that the user resizes, and no end for one without', () => {
        const at = (start: string, end: string) => ({
            start: new Date(start),
            startStr: start,
            end: new Date(end),
            endStr: end,
        });
        const event = at('2026-12-30T18:00:00Z', '2026-12-30T22:00:00Z');
        expect(setup().resized(row, event)!.data()).toEqual({ value: '2026-12-30T22:00:00.000Z' });
        const open = { ...row, record: { ...row.record, ends_at: null as never } };
        const moved = at('2026-12-31T18:00:00Z', '2026-12-31T19:00:00Z');
        expect(setup().dropped(open, moved)!.data()).toEqual({ value: '2026-12-31T18:00:00.000Z' });
    });

    it('are held by the space bar, where they may move', () => {
        const held = { key: '1', from: expect.anything(), to: expect.anything() };
        const space = press(' ');
        expect(setup().grabbed(space, row)).toEqual(held);
        expect(space.defaultPrevented).toBe(true);
        expect(setup().grabbed(press('Enter'), row)).toBeNull();
        expect(setup({ withoutMoves: true }).grabbed(press(' '), row)).toBeNull();
        expect(setup().grabbed(press(' '), undefined)).toBeNull();
    });

    it('move and grow by the arrows, drop on Enter and go back on Escape or Tab', () => {
        const rows = setup();
        const held = rows.grabbed(press(' '), row)!;
        const ask = (event: KeyboardEvent, changes = {}) => rows.heldKey(event, row, held, { ...place, ...changes });
        expect(ask(press('Enter'))).toBe('drop');
        expect(ask(press('Escape'))).toBe('cancel');
        const tab = press('Tab');
        expect(ask(tab)).toBe('cancel');
        expect(tab.defaultPrevented).toBe(false);
        expect(ask(press('ArrowRight', { metaKey: true }))).toBeNull();
        expect(ask(press('ArrowRight'))).toEqual({
            start: '2026-12-31T18:00:00.000Z',
            end: '2026-12-31T21:00:00.000Z',
        });
        expect(ask(press('ArrowDown', { shiftKey: true }))).toMatchObject({
            start: '2026-12-30T18:00:00Z',
            end: '2026-12-30T21:15:00.000Z',
        });
        const days = { start: new Date('2026-12-28T00:00:00Z'), end: new Date('2026-12-31T00:00:00Z') };
        expect(ask(press('ArrowRight'), { days })).toBeNull();
    });

    it('open their page, or the preview, and leave a new tab to the browser', () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const onPreview = vi.fn();
        const click = new MouseEvent('click', { cancelable: true });
        setup().open(row, new MouseEvent('click', { metaKey: true }), onPreview);
        expect(visit).not.toHaveBeenCalled();
        setup().open(row, click, onPreview);
        expect(visit).toHaveBeenCalledWith('/admin/meetups/1');
        expect(click.defaultPrevented).toBe(true);
        setup({}, 'preview').open({ ...row, clicks: true }, click, onPreview);
        expect(onPreview).toHaveBeenCalledWith('1');
        expect(visit).toHaveBeenCalledOnce();
    });

    it('start on the days or the hours that the user selects', () => {
        const dates = {
            start: new Date('2026-12-30T09:00:00Z'),
            startStr: '2026-12-30T09:00:00Z',
            end: new Date('2026-12-30T10:00:00Z'),
            endStr: '2026-12-30T10:00:00Z',
            allDay: false,
        };
        expect(selectedSlot(calendar, dates, 'UTC')).toEqual({
            start: '2026-12-30T09:00:00.000Z',
            end: '2026-12-30T10:00:00.000Z',
        });
        const days = { ...dates, startStr: '2026-12-30', endStr: '2027-01-01', allDay: true };
        expect(selectedSlot({ ...calendar, withoutTime: true }, days, 'UTC')).toEqual({
            start: '2026-12-30',
            end: '2026-12-31',
        });
    });

    it('stand on a grid of hours only where the view and the records have them', () => {
        const look = { narrow: false, color: 'primary' } as const;
        expect(calendarOptions('week', { ...look, timed: true })).toMatchObject({
            initialView: 'timeGridWeek',
            height: '70svh',
        });
        expect(calendarOptions('week', { ...look, timed: false }).initialView).toBe('dayGridWeek');
        expect(calendarOptions('agenda', { ...look, timed: false }).initialView).toBe('listMonth');
        expect(calendarOptions('month', { ...look, timed: false }).dayHeaderAlign).toBe('start');
        expect(calendarOptions('month', { ...look, timed: false, narrow: true }).dayHeaderAlign).toBe('center');
    });
});
