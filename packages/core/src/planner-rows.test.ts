// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import type { Filter, Planner, Resource } from './contract.gen';
import { countInLanes, plannerLanes, plannerRows } from './planner-rows';

const planner: Planner = { start: 'starts_at', end: 'ends_at', row: 'room_id' };
const row = {
    key: '1',
    record: { id: 1, name: 'Checkup', starts_at: '2027-01-06T09:00:00Z', ends_at: '2027-01-06T10:00:00Z', room_id: 3 },
    clicks: false,
};
const open = { ...row, record: { ...row.record, ends_at: null as never } };
const setup = (writable = ['starts_at', 'ends_at', 'room_id'], changes: Partial<Planner> = {}) =>
    plannerRows<typeof row>({
        planner: { ...planner, ...changes },
        resource: {
            slug: 'visits',
            modelLabel: 'visit',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'name',
            table: {},
        } as unknown as Resource,
        base: '/admin/visits',
        panelPath: '/admin',
        can: { '1': ['view'] },
        recordUrls: {},
        list: undefined,
        zone: 'UTC',
        edit: (_, column) =>
            writable.includes(column)
                ? ({ url: `/admin/visits/1/columns/${column}`, version: () => '"v7"' } as never)
                : null,
    });
const lanes = plannerLanes(planner, [{ value: null }, { value: '3', label: 'Room A' }, { value: '4' }], [], {}, 'None');
const press = (key: string, options: KeyboardEventInit = {}) =>
    new KeyboardEvent('keydown', { key, cancelable: true, ...options });

describe("a planner's rows", () => {
    it('are named by their related record, that of the records without one first', () => {
        expect(lanes.map(({ key, label }) => [key, label])).toEqual([
            ['', 'None'],
            ['3', 'Room A'],
            ['4', '4'],
        ]);
    });

    it("are those that the list's filter of the same relation keeps", () => {
        const filters = [{ component: 'SelectFilter', name: 'room_id', label: 'Room' }] as Filter[];
        const kept = plannerLanes(planner, [{ value: '3' }, { value: '4' }], filters, { room_id: '4' }, 'None');
        expect(kept.map(({ key }) => key)).toEqual(['4']);
    });

    it('count the records that stand in them', () => {
        const records = [row.record, { ...row.record, room_id: null }, { ...row.record, room_id: 9 }] as never[];
        expect(countInLanes(planner, lanes, records)).toBe(2);
        expect(countInLanes(planner, lanes.slice(1), records)).toBe(1);
    });
});

describe("a planner's records", () => {
    it('stand in their rows with what the user may do to them', () => {
        expect(setup().drawn([row], null, lanes)).toEqual([
            {
                key: '1',
                title: 'Checkup',
                place: { start: row.record.starts_at, end: row.record.ends_at, lane: '3' },
                start: '2027-01-06T09:00:00',
                end: '2027-01-06T10:00:00',
                allDay: false,
                url: '/admin/visits/1',
                isOpened: true,
                canMove: true,
                canResize: true,
            },
        ]);
        const fixed = setup([]).drawn([row], null, lanes)[0];
        expect(fixed).toMatchObject({ canMove: false, canResize: false });
        expect(setup().drawn([row], null, lanes.slice(0, 1))).toEqual([]);
        const to = { start: '2027-01-06T11:00:00Z', end: '2027-01-06T12:00:00Z', lane: '4' };
        expect(setup().drawn([row], { key: '1', from: to, to }, lanes)[0]).toMatchObject({
            place: to,
            start: '2027-01-06T11:00:00',
        });
    });

    it('have the color that the planner gives them, or none of their own', () => {
        const colored = { ...row, key: '2', record: { ...row.record, $layoutColor: 'danger' } };
        const drawn = setup(undefined, { color: 'info' }).drawn([colored, row], null, lanes);
        expect(drawn.map(({ color }) => color)).toEqual(['danger', undefined]);
    });

    it('write their time and their row in one request, and show both at once', () => {
        const write = setup().dropped(row, { minutes: 90 }, '4')!;
        expect(write).toMatchObject({ method: 'patch', url: '/admin/visits/1/columns/starts_at' });
        expect(write.version?.()).toBe('"v7"');
        expect(write.data()).toEqual({
            value: '2027-01-06T10:30:00.000Z',
            end: '2027-01-06T11:30:00.000Z',
            row: '4',
        });
        expect(write.optimistic({ records: { data: [row.record] } } as never)).toMatchObject({
            records: { data: [{ id: 1, starts_at: '2027-01-06T10:30:00.000Z', room_id: '4' }] },
        });
    });

    it('write the row alone when it changes, with the time as it is, and none for no row', () => {
        expect(setup().dropped(row, { minutes: 0 }, '')!.data()).toEqual({
            value: row.record.starts_at,
            end: row.record.ends_at,
            row: null,
        });
    });

    it('write no row that stays and no end that they lack', () => {
        expect(setup().dropped(row, { minutes: 15 }, undefined)!.data()).not.toHaveProperty('row');
        expect(setup().dropped(open, { minutes: 15 }, undefined)!.data()).toEqual({
            value: '2027-01-06T09:15:00.000Z',
        });
        expect(setup().dropped(row, { minutes: 0 }, '3')).toBeNull();
    });

    it('write nothing that the user may not', () => {
        expect(setup(['starts_at', 'ends_at']).dropped(row, { minutes: 15 }, '4')).toBeNull();
        expect(setup(['starts_at', 'ends_at']).canChangeLane(row)).toBe(false);
        expect(setup([]).dropped(row, { minutes: 15 }, undefined)).toBeNull();
    });

    it('end where the user resizes them, from the hour that they take without an end', () => {
        const write = setup().resized(open, { minutes: 30 })!;
        expect(write.url).toBe('/admin/visits/1/columns/ends_at');
        expect(write.data()).toEqual({ value: '2027-01-06T10:30:00.000Z' });
        expect(setup().resized(row, { minutes: -60 })).toBeNull();
    });
});

describe('the keyboard', () => {
    const held = setup().grabbed(press(' '), row)!;
    const ask = (event: KeyboardEvent, writable?: string[], rtl = false) =>
        setup(writable).heldKey(event, row, held, {
            view: 'day',
            days: { first: '2027-01-06', last: '2027-01-06' },
            lanes,
            rtl,
        });

    it('takes hold of a record that may move', () => {
        expect(held.to).toEqual({ start: row.record.starts_at, end: row.record.ends_at, lane: '3' });
        expect(setup().grabbed(press('Enter'), row)).toBeNull();
        expect(setup([]).grabbed(press(' '), row)).toBeNull();
    });

    it('moves it along its row and to the rows beside it', () => {
        expect(ask(press('ArrowRight'))).toMatchObject({ start: '2027-01-06T09:15:00.000Z', lane: '3' });
        expect(ask(press('ArrowRight'), undefined, true)).toMatchObject({ start: '2027-01-06T08:45:00.000Z' });
        expect(ask(press('ArrowDown'))).toMatchObject({ start: row.record.starts_at, lane: '4' });
        expect(ask(press('ArrowUp'))).toMatchObject({ lane: '' });
        expect(ask(press('ArrowDown'), ['starts_at', 'ends_at'])).toBeNull();
    });

    it('moves its end with Shift', () => {
        expect(ask(press('ArrowRight', { shiftKey: true }))).toEqual({
            start: row.record.starts_at,
            end: '2027-01-06T10:15:00.000Z',
            lane: '3',
        });
        expect(ask(press('ArrowDown', { shiftKey: true }))).toBeNull();
        expect(ask(press('ArrowRight', { shiftKey: true }), ['starts_at', 'room_id'])).toBeNull();
    });

    it('drops it, puts it back and leaves the other keys to the page', () => {
        expect(ask(press('Enter'))).toBe('drop');
        expect(ask(press('Escape'))).toBe('cancel');
        expect(ask(press('Tab'))).toBe('cancel');
        expect(ask(press('a', { ctrlKey: true }))).toBeNull();
    });
});
