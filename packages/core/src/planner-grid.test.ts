// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import english from '../lang/en.json';
import { wordsOf } from '../test/words';
import type { Planner, Resource } from './contract.gen';
import { createPlannerGrid, type DrawPlanner, type PlannerGridOptions, type PlannerLook } from './planner-grid';
import { plannerLanes } from './planner-rows';
import type { RecordWrite } from './writes';

vi.mock('@ui-sdk/core', () => ({ announce: vi.fn() }));

const t = wordsOf(english);
const planner: Planner = {
    start: 'starts_at',
    end: 'ends_at',
    row: 'room_id',
    hours: { from: '08:00', until: '18:00' },
};
const visit = {
    id: 1,
    name: 'Checkup',
    starts_at: '2027-01-06T09:00:00Z',
    ends_at: '2027-01-06T10:00:00Z',
    room_id: 3,
};
const rowsOf = (...records: object[]) =>
    records.map((record) => ({ key: String((record as typeof visit).id), record: record as never, clicks: false }));
const lunch = { start: '2027-01-06T12:00:00Z', end: '2027-01-06T13:00:00Z' };
const lanes = plannerLanes(
    planner,
    [{ value: null }, { value: '3', label: 'Room A', unavailable: [lunch] }, { value: '4', label: 'Room B' }],
    [],
    {},
    'None',
);

type Row = ReturnType<typeof rowsOf>[number];
type Drawn = Parameters<DrawPlanner>[1];

let target: HTMLElement;
let drawn: Drawn;
let sets: Partial<PlannerLook>[];
const writes: RecordWrite[] = [];
const destroyed = vi.fn();
const onPreview = vi.fn();

// Draws the records' cards alone, as the library does: every one anew for another list of them.
const draw: DrawPlanner = (element, options) => {
    drawn = options;
    sets = [];
    const show = () => {
        element.replaceChildren(
            ...drawn.events.map((event) => {
                const article = document.createElement('article');
                const content = drawn.eventContent({
                    event: {
                        ...event,
                        display: event.display ?? 'auto',
                        start: new Date(event.start),
                        end: new Date(event.end),
                        extendedProps: { ...event.extendedProps },
                    },
                });
                article.append(...content.domNodes);
                return article;
            }),
        );
    };
    show();
    return {
        setOptions: (changes) => {
            sets.push(changes);
            drawn = { ...drawn, ...changes };
            if (changes.events) show();
        },
        destroy: () => {
            destroyed();
            element.replaceChildren();
        },
    };
};

const optionsOf = (changes: Partial<PlannerGridOptions<Row>> = {}): PlannerGridOptions<Row> => ({
    planner,
    resource: {
        slug: 'visits',
        modelLabel: 'visit',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'name',
        table: {},
    } as unknown as Resource,
    base: '/admin/visits',
    panelPath: '/admin',
    can: { '1': ['view', 'update'] },
    recordUrls: {},
    list: undefined,
    edit: (_, column) => ({ url: `/admin/visits/1/columns/${column}`, version: () => undefined }) as never,
    lanes,
    rows: rowsOf(visit),
    view: 'day',
    date: '2027-01-06',
    weekStart: 1,
    locale: 'en',
    timeZone: 'UTC',
    rtl: false,
    t,
    instructions: 'instructions',
    createUrl: '/admin/visits/create',
    onWrite: (write) => writes.push(write),
    onPreview,
    ...changes,
});

const card = () => target.querySelector<HTMLElement>('[data-event="1"]')!;
const press = (key: string, options: KeyboardEventInit = {}) =>
    (document.activeElement ?? document.body).dispatchEvent(
        new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...options }),
    );
const moved = {
    event: { id: '1', title: '', display: 'auto', start: new Date(), end: new Date(), extendedProps: {} },
    revert: vi.fn(),
};
const step = (seconds: number) => ({ days: 0, seconds });

beforeEach(() => {
    target = document.createElement('div');
    document.body.append(target);
    writes.length = 0;
    vi.stubGlobal(
        'ResizeObserver',
        class {
            observe() {}
            disconnect() {}
        },
    );
});
afterEach(() => {
    target.remove();
    vi.clearAllMocks();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

describe('the grid', () => {
    it('draws the rows, the records and the time that a row is not free', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        expect(drawn).toMatchObject({
            view: 'resourceTimelineDay',
            slotMinTime: '08:00',
            slotMaxTime: '18:00',
            selectable: true,
            resources: [
                { id: '', title: 'None' },
                { id: '3', title: 'Room A' },
                { id: '4', title: 'Room B' },
            ],
        });
        expect(drawn.events.map(({ id, resourceIds, display }) => [id, resourceIds, display])).toEqual([
            ['1', ['3'], undefined],
            ['unavailable 3 0', ['3'], 'background'],
        ]);
        expect(target.textContent).toContain('Not free: Wednesday, January 6, 2027');
        grid.destroy();
        expect(destroyed).toHaveBeenCalledOnce();
    });

    it('draws a week as days, without an undefined option, which the library reads as a duration', () => {
        const grid = createPlannerGrid(target, draw, optionsOf({ view: 'week', createUrl: null }));
        expect(drawn).toMatchObject({ slotDuration: { days: 1 }, selectable: false });
        for (const name of ['slotMinTime', 'slotMaxTime', 'slotWidth', 'snapDuration'])
            expect(drawn).not.toHaveProperty(name);
        grid.destroy();
    });

    it('tells the library what changed alone, and starts again for another period', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        grid.setOptions(optionsOf());
        expect(sets).toEqual([]);
        grid.setOptions(optionsOf({ rows: rowsOf({ ...visit, room_id: 4 }) }));
        expect(sets.map((changes) => Object.keys(changes))).toEqual([['events']]);
        grid.setOptions(optionsOf({ date: '2027-01-07' }));
        expect(destroyed).toHaveBeenCalledOnce();
        expect(drawn.date).toBe('2027-01-07');
        grid.destroy();
    });
});

describe('the roles of the library', () => {
    it('leave each row that it draws, also after the call that changed it', async () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        const row = document.createElement('div');
        row.setAttribute('role', 'rowheader');
        target.append(row);
        await vi.waitFor(() => expect(row.hasAttribute('role')).toBe(false));
        grid.destroy();
    });
});

describe('a record', () => {
    it('is a link that says its row and its time, and how the keyboard moves it', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        expect(card().tagName).toBe('A');
        expect(card().getAttribute('href')).toBe('/admin/visits/1/edit');
        expect(card().getAttribute('aria-label')).toMatch(
            /^Checkup, 9:00\sAM – 10:00\sAM, Room A, Wednesday, January 6, 2027$/,
        );
        expect(card().textContent).toMatch(/^Checkup 9:00\sAM – 10:00\sAM$/);
        expect(card().getAttribute('aria-describedby')).toBe('instructions');
        const go = vi.spyOn(router, 'visit').mockImplementation(() => undefined as never);
        card().click();
        expect(go).toHaveBeenCalledWith('/admin/visits/1/edit');
        grid.destroy();
    });

    it('shows its start alone in a month and without an end, and says the end that it has', () => {
        const rows = rowsOf(visit, { ...visit, id: 2, ends_at: null });
        const grid = createPlannerGrid(target, draw, optionsOf({ view: 'month', rows }));
        const open = target.querySelector('[data-event="2"]')!;
        expect(card().textContent).toMatch(/^Checkup 9:00\sAM$/);
        expect(card().getAttribute('aria-label')).toMatch(/^Checkup, 9:00\sAM – 10:00\sAM, /);
        expect(open.textContent).toMatch(/^Checkup 9:00\sAM$/);
        expect(open.getAttribute('aria-label')).toMatch(/^Checkup, 9:00\sAM, /);
        grid.destroy();
    });

    it('keeps the direction of its own title, its time and the name of its row', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        expect([...card().querySelectorAll('bdi')].map((text) => text.textContent)).toEqual([
            'Checkup',
            expect.stringMatching(/^9:00/),
        ]);
        const [name] = drawn.resourceLabelContent({ resource: { id: '3' } }).domNodes as HTMLElement[];
        expect([name.tagName, name.title]).toEqual(['BDI', 'Room A']);
        grid.destroy();
    });

    it('has its own color or that of the planner, and keeps it under the pointer', () => {
        const rows = rowsOf({ ...visit, $layoutColor: 'warning' }, { ...visit, id: 2 });
        const grid = createPlannerGrid(target, draw, optionsOf({ planner: { ...planner, color: 'info' }, rows }));
        expect(card().className).toContain('color-warning');
        expect(card().className).not.toContain('color-info');
        expect(target.querySelector('[data-event="2"]')!.className).toContain('color-info');
        const copyOf = (extendedProps: Record<string, unknown>) =>
            drawn.eventContent({
                event: { id: '1', title: '', display: 'preview', start: new Date(), end: new Date(), extendedProps },
            }).domNodes[0] as HTMLElement;
        expect(copyOf({ ...drawn.events[0].extendedProps }).className).toContain('color-warning');
        expect(copyOf({}).className).toContain('color-info');
        grid.destroy();
    });

    it('opens nothing with the click that ends a drag', () => {
        vi.useFakeTimers();
        const grid = createPlannerGrid(target, draw, optionsOf());
        const go = vi.spyOn(router, 'visit').mockImplementation(() => undefined as never);
        drawn.eventDragStart();
        drawn.eventDragStop();
        card().click();
        expect(go).not.toHaveBeenCalled();
        vi.runAllTimers();
        card().click();
        expect(go).toHaveBeenCalledOnce();
        grid.destroy();
        vi.useRealTimers();
    });

    it('opens the preview from a button', () => {
        const previews = { ...optionsOf().resource, table: { recordClick: 'preview' } } as unknown as Resource;
        const rows = rowsOf(visit).map((row) => ({ ...row, clicks: true }));
        const grid = createPlannerGrid(target, draw, optionsOf({ resource: previews, rows }));
        expect(card().tagName).toBe('BUTTON');
        card().click();
        expect(onPreview).toHaveBeenCalledWith('1');
        grid.destroy();
    });
});

describe('a pointer', () => {
    it('writes the time and the row that a record drops in, by the step rather than by the date', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        drawn.eventDrop({ ...moved, delta: step(5400), newResource: { id: '4' } });
        expect(writes[0].data()).toEqual({
            value: '2027-01-06T10:30:00.000Z',
            end: '2027-01-06T11:30:00.000Z',
            row: '4',
        });
        drawn.eventResize({ ...moved, endDelta: step(1800) });
        expect(writes[1].data()).toEqual({ value: '2027-01-06T10:30:00.000Z' });
        expect(moved.revert).not.toHaveBeenCalled();
        drawn.eventDrop({ ...moved, delta: step(0) });
        expect(moved.revert).toHaveBeenCalledOnce();
        grid.destroy();
    });

    it('takes no record to a row that the user may not write', () => {
        const edit: PlannerGridOptions<Row>['edit'] = (row, column) =>
            column === 'room_id' ? null : optionsOf().edit(row, column);
        const grid = createPlannerGrid(target, draw, optionsOf({ edit }));
        expect(drawn.dragConstraint({ ...moved, newResource: { id: '4' } })).toBe(false);
        expect(drawn.dragConstraint(moved)).toBe(true);
        grid.destroy();
    });

    it('opens the create page with the time and the row that the user selects, an hour for a click', () => {
        const go = vi.spyOn(router, 'visit').mockImplementation(() => undefined as never);
        const grid = createPlannerGrid(target, draw, optionsOf({ timeZone: 'Asia/Ho_Chi_Minh' }));
        const at = { allDay: false, resource: { id: '4' } };
        const filled = () => Object.fromEntries(new URL(String(go.mock.lastCall![0]), 'http://x').searchParams);
        drawn.select({ ...at, startStr: '2027-01-06T09:00:00', endStr: '2027-01-06T10:30:00' });
        expect(filled()).toEqual({
            'fill[starts_at]': '2027-01-06T02:00:00.000Z',
            'fill[ends_at]': '2027-01-06T03:30:00.000Z',
            'fill[room_id]': '4',
        });
        drawn.select({ ...at, resource: { id: '' }, startStr: '2027-01-06T09:00:00', endStr: '2027-01-06T09:15:00' });
        expect(filled()).toEqual({
            'fill[starts_at]': '2027-01-06T02:00:00.000Z',
            'fill[ends_at]': '2027-01-06T03:00:00.000Z',
        });
        grid.destroy();
    });
});

describe('the keyboard', () => {
    it('moves a record to another time and another row, and says each place', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        card().focus();
        press(' ');
        expect(target.hasAttribute('data-holding')).toBe(true);
        expect(announce).toHaveBeenLastCalledWith(expect.stringMatching(/^Picked up Checkup, Room A, /));
        press('ArrowRight');
        press('ArrowDown');
        expect(announce).toHaveBeenLastCalledWith(expect.stringMatching(/^Checkup, Room B, .*9:15/));
        expect(drawn.events[0]).toMatchObject({ resourceIds: ['4'], start: '2027-01-06T09:15:00' });
        press('Enter');
        expect(announce).toHaveBeenLastCalledWith(expect.stringMatching(/^Dropped Checkup, Room B, /));
        expect(writes.map((write) => write.data())).toEqual([
            { value: '2027-01-06T09:15:00.000Z', end: '2027-01-06T10:15:00.000Z', row: '4' },
        ]);
        expect(target.hasAttribute('data-holding')).toBe(false);
        grid.destroy();
    });

    it('puts a record back on Escape, a press of the pointer and another period', () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        const lets = [
            () => press('Escape'),
            () => document.body.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true })),
            () => grid.setOptions(optionsOf({ view: 'week' })),
        ];
        for (const letGo of lets) {
            card().focus();
            press(' ');
            press('ArrowDown');
            expect(drawn.events[0].resourceIds).toEqual(['4']);
            letGo();
            expect(drawn.events[0].resourceIds).toEqual(['3']);
            expect(target.hasAttribute('data-holding')).toBe(false);
        }
        expect(writes).toEqual([]);
        grid.destroy();
    });

    it('gives the focus back to the record that the grid drew anew', async () => {
        const grid = createPlannerGrid(target, draw, optionsOf());
        card().focus();
        grid.setOptions(optionsOf({ rows: rowsOf({ ...visit, room_id: 4 }) }));
        expect(document.activeElement).toBe(document.body);
        await vi.waitFor(() => expect(document.activeElement).toBe(card()));
        grid.destroy();
    });
});
