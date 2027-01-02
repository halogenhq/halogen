import { router } from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import { addDays } from '@ui-sdk/core/date';
import { refocusEvent } from './calendar-grid';
import type { CalendarRow } from './calendar-rows';
import {
    calendarZone,
    daysSlot,
    instantOf,
    slotUrl,
    SNAP_MINUTES,
    spanWords,
    type CalendarSpan,
} from './calendar-span';
import { cn } from './cn';
import { colorClass } from './color-map';
import type { Color, PlannerView } from './contract.gen';
import { nativeText, wireOf } from './date-time';
import type { Translator } from './i18n';
import { sameJson } from './json';
import {
    plannerRows,
    type HeldPlannerRecord,
    type PlannerLane,
    type PlannerPlace,
    type PlannerRowsOptions,
} from './planner-rows';
import { drawnHours, plannerDays, shadedTimes } from './planner-span';
import type { RecordWrite } from './writes';

type Content = { domNodes: Node[] };
type GridEvent = {
    id: string | number;
    title: unknown;
    display: string;
    start: Date;
    end: Date;
    extendedProps: Record<string, unknown>;
};
type Moved = { days: number; seconds: number };
type GridRow = { id: string };

// A record's card: a link, a button where a click opens the preview or the keyboard moves the record, or neither.
type CardProps = {
    row: string;
    days: string;
    from: string;
    // None for a record without an end.
    until: string | null;
    color: Color | undefined;
    url: string | undefined;
    isPressed: boolean;
    canMove: boolean;
    isHeld: boolean;
};

// What the planner asks of Event Calendar's resource timeline, by its names.
export type PlannerLook = {
    view: string;
    date: string;
    firstDay: 0 | 1 | 2 | 3 | 4 | 5 | 6;
    locale: string;
    timeZone: string;
    resources: { id: string; title: string }[];
    events: {
        id: string;
        title: string;
        resourceIds: string[];
        start: string;
        end: string;
        allDay: boolean;
        display?: 'background';
        startEditable?: boolean;
        durationEditable?: boolean;
        // What the record's card reads, which the grid draws again only with the event.
        extendedProps?: CardProps;
    }[];
    selectable: boolean;
    slotDuration: string | { days: number };
    slotMinTime?: string;
    slotMaxTime?: string;
    slotWidth?: number;
    snapDuration?: string;
};

// What it always does, which reads the planner as it is.
type PlannerBehaviour = {
    headerToolbar: { start: string; center: string; end: string };
    columnWidth: string;
    slotLabelFormat: { hour: 'numeric' };
    scrollTime: string;
    nowIndicator: boolean;
    editable: boolean;
    eventGap: number;
    longPressDelay: number;
    selectMinDistance: number;
    eventOrder: (a: GridOrder, b: GridOrder) => number;
    dayHeaderFormat: (day: Date) => Content;
    resourceLabelContent: (info: { resource: GridRow }) => Content;
    eventContent: (info: { event: GridEvent }) => Content;
    eventDidMount: (info: { el: HTMLElement; event: GridEvent }) => void;
    eventDragStart: () => void;
    eventDragStop: () => void;
    eventResizeStart: () => void;
    eventResizeStop: () => void;
    dragConstraint: (info: { event: GridEvent; newResource?: GridRow }) => boolean;
    eventDrop: (info: { event: GridEvent; delta: Moved; newResource?: GridRow; revert: () => void }) => void;
    eventResize: (info: { event: GridEvent; endDelta: Moved; revert: () => void }) => void;
    select: (info: { startStr: string; endStr: string; allDay: boolean; resource: GridRow }) => void;
};

type GridOrder = { start: Date; end: Date; resourceIds: (string | number)[] };

// How a renderer draws the grid in `target` with Event Calendar, which core doesn't import.
export type DrawPlanner = (
    target: HTMLElement,
    options: PlannerLook & PlannerBehaviour,
) => { setOptions: (changes: Partial<PlannerLook>) => void; destroy: () => void };

export type PlannerGridOptions<Row extends CalendarRow> = Omit<PlannerRowsOptions<Row>, 'zone'> & {
    lanes: PlannerLane[];
    rows: Row[];
    view: PlannerView;
    date: string;
    weekStart: number;
    locale: string;
    // The panel's, whose clock a planner of moments shows.
    timeZone: string;
    rtl: boolean;
    t: Translator;
    // The id of the element that says how the keyboard moves a record.
    instructions: string;
    // None when the user creates no record from the list.
    createUrl: string | null;
    onWrite: (write: RecordWrite) => void;
    onPreview: (key: string) => void;
};

export type PlannerGrid<Row extends CalendarRow> = {
    setOptions: (options: PlannerGridOptions<Row>) => void;
    destroy: () => void;
};

const VIEWS: Record<PlannerView, string> = {
    day: 'resourceTimelineDay',
    week: 'resourceTimelineWeek',
    month: 'resourceTimelineMonth',
};

const SLOT_MINUTES = 30;
// The least width of half an hour, in pixels. The hours share what room there is beyond it.
const SLOT_WIDTH = 40;

// A planner's records in the rows that they belong to, which the user opens, moves and resizes with a pointer and with the
// keyboard, and where they select a time for a new one.
export function createPlannerGrid<Row extends CalendarRow>(
    target: HTMLElement,
    draw: DrawPlanner,
    initial: PlannerGridOptions<Row>,
): PlannerGrid<Row> {
    let options = initial;
    let model = modelOf(initial);
    let held: HeldPlannerRecord | null = null;
    // The record that holds the focus, which the grid draws anew as it changes.
    let focused: string | null = null;
    let isDragging = false;
    let slotWidth = SLOT_WIDTH;
    let drawing: ReturnType<DrawPlanner> | undefined;
    let drawn: PlannerLook | undefined;
    let stopRefocus = () => {};
    let stopHolding = () => {};

    function modelOf(given: PlannerGridOptions<Row>) {
        const zone = calendarZone(given.planner, given.timeZone);
        return {
            zone,
            shows: plannerRows<Row>({ ...given, zone }),
            states: new Map(given.rows.map((row) => [row.key, row])),
            days: plannerDays(given.view, given.date, given.weekStart),
        };
    }

    const rowOf = (key: string | number | undefined) => model.states.get(String(key));
    const laneLabel = ({ lane }: PlannerPlace) => options.lanes.find(({ key }) => key === lane)?.label ?? '';
    const whenOf = (span: CalendarSpan, withoutTime = options.planner.withoutTime) =>
        spanWords({ ...options.planner, withoutTime }, span, model.zone, options.locale);
    const wordsOf = (row: Row, place: PlannerPlace) => ({
        label: model.shows.titleOf(row),
        row: laneLabel(place),
        when: whenOf(place),
    });

    function look(): PlannerLook {
        const { planner, rows, lanes, view, date, weekStart, locale, timeZone, createUrl, t } = options;
        const { shows, days, zone } = model;
        const records = shows.drawn(rows, held, lanes);
        const clock = clockOf(locale, zone);
        const timeOf = (value: string) => (planner.withoutTime ? '' : clock(instantOf(planner, value)));
        const shades = lanes.flatMap((lane) =>
            shadedTimes(planner, view, lane.unavailable, days, zone).map(({ start, end, allDay }, index) => ({
                id: `unavailable ${lane.key} ${index}`,
                title: t('table.planner.unavailable', { when: shadeWords(start, end, allDay, locale) }),
                resourceIds: [lane.key],
                start,
                end,
                allDay,
                display: 'background' as const,
            })),
        );
        const common = {
            view: VIEWS[view],
            date,
            firstDay: weekStart as PlannerLook['firstDay'],
            locale,
            timeZone,
            resources: lanes.map(({ key, label }) => ({ id: key, title: label })),
            events: [
                ...records.map(
                    ({ key, title, color, place, start, end, allDay, url, isOpened, canMove, canResize }) => ({
                        id: key,
                        title,
                        resourceIds: [place.lane],
                        start,
                        end,
                        allDay,
                        startEditable: canMove,
                        durationEditable: canResize,
                        extendedProps: {
                            row: laneLabel(place),
                            days: whenOf(place, true),
                            from: timeOf(place.start),
                            until: place.end && timeOf(place.end),
                            color,
                            url,
                            isPressed: isOpened || canMove,
                            canMove,
                            isHeld: held?.key === key,
                        },
                    }),
                ),
                ...shades,
            ],
            selectable: createUrl !== null,
        };
        if (view !== 'day') return { ...common, slotDuration: { days: 1 } };
        const { from, until } = drawnHours(planner, date, records);
        return {
            ...common,
            slotDuration: `00:${SLOT_MINUTES}`,
            snapDuration: `00:${SNAP_MINUTES}`,
            slotMinTime: from,
            slotMaxTime: until,
            slotWidth,
        };
    }

    function save(write: RecordWrite | null): boolean {
        if (write) options.onWrite(write);
        return write !== null;
    }

    const endDrag = () => {
        // The click that ends a drag comes after this.
        setTimeout(() => (isDragging = false));
    };
    const startDrag = () => {
        release('cancel');
        isDragging = true;
    };

    const behaviour: PlannerBehaviour = {
        headerToolbar: { start: '', center: '', end: '' },
        columnWidth: 'minmax(6.5rem, 1fr)',
        slotLabelFormat: { hour: 'numeric' },
        scrollTime: '08:00',
        nowIndicator: true,
        editable: true,
        eventGap: 4,
        longPressDelay: 400,
        // A click takes a time as a drag does.
        selectMinDistance: 0,
        // The order of the tab key: a row after the other, each by its time.
        eventOrder: (a, b) => {
            const at = ({ resourceIds: [lane] }: GridOrder) =>
                options.lanes.findIndex(({ key }) => key === String(lane));
            return at(a) - at(b) || +a.start - +b.start || +b.end - +a.end;
        },
        dayHeaderFormat: (day) => {
            const today = nativeText(new Date().toISOString(), {}, options.timeZone, 19).slice(0, 10);
            const weekday = new Intl.DateTimeFormat(options.locale, { weekday: 'short' }).format(day);
            const isToday = today === dateOf(day);
            return {
                domNodes: [
                    element('span', '', weekday),
                    element(
                        'span',
                        cn(
                            'inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1',
                            isToday && 'bg-primary text-primary-foreground',
                        ),
                        new Intl.DateTimeFormat(options.locale, { day: 'numeric' }).format(day),
                    ),
                ],
            };
        },
        resourceLabelContent: ({ resource }) => {
            const label = options.lanes.find(({ key }) => key === resource.id)?.label ?? '';
            const name = element('bdi', 'line-clamp-2 leading-snug wrap-anywhere', label);
            name.title = label;
            return { domNodes: [name] };
        },
        eventContent: ({ event }) => {
            const isShade = event.display === 'background';
            return {
                domNodes: [isShade ? element('span', 'sr-only', String(event.title)) : cardOf(event)],
            };
        },
        eventDidMount: ({ el, event }) => {
            // Each record is a link or a button of its own in it.
            el.setAttribute('role', 'none');
            const row = event.display === 'background' ? undefined : rowOf(event.id);
            if (row) el.title = model.shows.titleOf(row);
        },
        eventDragStart: startDrag,
        eventDragStop: endDrag,
        eventResizeStart: startDrag,
        eventResizeStop: endDrag,
        dragConstraint: ({ event, newResource }) => {
            const row = rowOf(event.id);
            return !newResource || (!!row && model.shows.canChangeLane(row));
        },
        // The grid's own dates are off by an hour where the browser's clock skips one, and its steps never.
        eventDrop: ({ event, delta, newResource, revert }) => {
            const row = rowOf(event.id);
            if (!row || !save(model.shows.dropped(row, stepOf(delta), newResource?.id))) revert();
        },
        eventResize: ({ event, endDelta, revert }) => {
            const row = rowOf(event.id);
            if (!row || !save(model.shows.resized(row, stepOf(endDelta)))) revert();
        },
        select: ({ startStr, endStr, allDay, resource }) => {
            const { planner, createUrl } = options;
            const { zone } = model;
            const at = (wall: string) =>
                wireOf({ date: wall.slice(0, 10), time: wall.slice(11, 19) }, planner, zone) ?? wall;
            // A click takes the step that it is on, for which an hour stands.
            const isClick = Date.parse(`${endStr}Z`) - Date.parse(`${startStr}Z`) <= SNAP_MINUTES * 60_000;
            const slot = allDay
                ? daysSlot(planner, startStr.slice(0, 10), addDays(endStr.slice(0, 10), -1), zone)
                : { start: at(startStr), end: isClick ? null : at(endStr) };
            const url = slotUrl(createUrl!, planner, slot, zone);
            const lane = new URLSearchParams(resource.id && { [`fill[${planner.row}]`]: resource.id });
            router.visit(lane.size > 0 ? `${url}&${lane}` : url);
        },
    };

    // The pointer's own copy of a record, and the time that it selects, which has no record, take no focus.
    function cardOf({ id, title, display, start, end, extendedProps }: GridEvent): HTMLElement {
        const given = extendedProps as Partial<CardProps>;
        const props = display === 'preview' ? undefined : (extendedProps as CardProps);
        const card = document.createElement(props?.url ? 'a' : props?.isPressed ? 'button' : 'div');
        card.className = cn(
            'flex w-full min-w-0 flex-col overflow-clip rounded-md border border-s-3 px-1.5 py-1 text-start text-xs text-foreground outline-offset-1 focus-visible:outline-2 focus-visible:outline-ring',
            colorClass(given.color ?? options.planner.color ?? 'primary', 'event'),
            (!props || props.isHeld) && 'shadow-lg',
        );
        const line = (value: HTMLElement) => {
            const made = element('span', 'sticky start-[calc(var(--ec-sidebar-width)+0.5rem)] max-w-full self-start');
            made.append(value);
            return made;
        };
        card.append(line(element('bdi', 'block truncate font-medium', String(title))));
        let time = '';
        if (!options.planner.withoutTime) {
            const clock = clockOf(options.locale);
            const from = props?.from ?? clock(start);
            const until = props ? props.until : given.until === null ? null : clock(end);
            time = until ? `${from} – ${until}` : from;
            // The end wraps out of sight where it doesn't fit beside the start.
            const shown = element('bdi', 'flex h-[1lh] flex-wrap overflow-clip tabular-nums');
            shown.append(element('span', 'max-w-full truncate', from));
            if (until && options.view !== 'month') shown.append(element('span', 'whitespace-pre', ` – ${until}`));
            // The space keeps the two apart as words, as the name has them.
            card.append(' ', line(shown));
        }
        if (!props) return card;
        card.dataset.event = String(id);
        // What the card shows opens its name, in the same order, for who says it to click the card.
        const label = [title, time].filter(Boolean).join(', ');
        card.setAttribute('aria-label', options.t('table.planner.move', { label, row: props.row, when: props.days }));
        if (props.canMove) card.setAttribute('aria-describedby', options.instructions);
        if (card instanceof HTMLAnchorElement) {
            card.href = props.url!;
            // The browser would drag the link itself.
            card.draggable = false;
        } else if (card instanceof HTMLButtonElement) card.type = 'button';
        else card.setAttribute('role', 'group');
        return card;
    }

    // The grid's roles name a table whose cells hold nothing, while each record says its own row and time.
    function withoutRoles() {
        for (const part of target.querySelectorAll('[role]')) {
            if (part.closest('.ec-events')) continue;
            for (const name of ['role', 'aria-colindex', 'aria-colspan']) part.removeAttribute(name);
        }
        for (const day of target.querySelectorAll('.ec-header time')) day.removeAttribute('aria-label');
        const main = target.querySelector<HTMLElement>('.ec-main');
        // Without a record to focus, the keyboard has nothing else to scroll the grid with.
        if (main) main.tabIndex = 0;
    }

    const frameOf = ({ view, date, locale, timeZone, firstDay }: PlannerLook) =>
        [view, date, locale, timeZone, firstDay, options.rtl].join(' ');
    let frame = '';

    function redraw() {
        const next = look();
        const before = drawn;
        drawn = next;
        if (!drawing || frame !== frameOf(next)) {
            drawing?.destroy();
            frame = frameOf(next);
            drawing = draw(target, { ...behaviour, ...next });
            measure();
        } else {
            const changes = Object.entries(next).filter(
                ([name, value]) => !sameJson(value, before?.[name as keyof PlannerLook]),
            );
            if (changes.length === 0) return;
            drawing.setOptions(Object.fromEntries(changes));
        }
        stopRefocus();
        stopRefocus = focused === null ? () => {} : refocusEvent(target, (card) => card.dataset.event === focused);
    }

    // Gives the hours the room that the names of the rows leave.
    function measure() {
        const main = target.querySelector<HTMLElement>('.ec-main');
        const names = target.querySelector<HTMLElement>('.ec-sidebar');
        if (!main || !names || !drawn?.slotMinTime || !drawn.slotMaxTime) return;
        const hours = Number(drawn.slotMaxTime.slice(0, 2)) - Number(drawn.slotMinTime.slice(0, 2));
        const room = (main.clientWidth - names.offsetWidth) / (hours * (60 / SLOT_MINUTES));
        const width = Math.max(SLOT_WIDTH, Math.floor(room));
        if (width === slotWidth) return;
        slotWidth = width;
        redraw();
    }

    function hold(next: HeldPlannerRecord | null) {
        held = next;
        target.toggleAttribute('data-holding', held !== null);
        if (!held) stopHolding();
        redraw();
    }
    function release(message: 'drop' | 'cancel') {
        const row = held && rowOf(held.key);
        if (!held || !row) return;
        const { from, to } = held;
        announce(options.t(`table.planner.${message}`, wordsOf(row, message === 'drop' ? to : from)));
        if (message === 'drop') save(model.shows.writeTo(row, to));
        hold(null);
    }
    // The grid draws a record that moves as another element, which leaves the keys to the document until the new one takes
    // the focus.
    function startHolding() {
        const ended = new AbortController();
        const listening = { capture: true, signal: ended.signal };
        document.addEventListener('keydown', onHeldKey, listening);
        document.addEventListener('pointerdown', () => release('cancel'), listening);
        stopHolding = () => ended.abort();
    }
    function onHeldKey(event: KeyboardEvent) {
        const row = held && rowOf(held.key);
        if (!held || !row) return;
        const { view, lanes, rtl, t } = options;
        const to = model.shows.heldKey(event, row, held, { view, days: model.days, lanes, rtl });
        if (to === null) return;
        if (to === 'drop' || to === 'cancel') return release(to);
        announce(t('table.planner.move', wordsOf(row, to)));
        hold({ ...held, to });
    }

    const recordAt = ({ target: at }: Event) =>
        rowOf((at as Element).closest<HTMLElement>('[data-event]')?.dataset.event);
    const listened = new AbortController();
    const { signal } = listened;
    target.addEventListener(
        'keydown',
        (event) => {
            const row = recordAt(event);
            const grabbed = held || !row ? null : model.shows.grabbed(event, row);
            if (!row || !grabbed) return;
            announce(options.t('table.planner.grab', wordsOf(row, grabbed.to)));
            startHolding();
            hold(grabbed);
        },
        { signal },
    );
    target.addEventListener(
        'click',
        (event) => {
            const row = recordAt(event);
            if (!row) return;
            if (isDragging) event.preventDefault();
            else model.shows.open(row, event, options.onPreview);
        },
        { signal },
    );
    target.addEventListener('focusin', (event) => (focused = recordAt(event)?.key ?? null), { signal });
    target.addEventListener(
        'focusout',
        ({ relatedTarget }) => {
            if (relatedTarget) focused = null;
        },
        { signal },
    );

    // The grid draws a change after the call that asks for it.
    const redrawn = new MutationObserver(withoutRoles);
    redrawn.observe(target, { childList: true, subtree: true });
    redraw();
    const observer = new ResizeObserver(measure);
    observer.observe(target);

    return {
        setOptions: (next) => {
            const before = options;
            options = next;
            model = modelOf(next);
            // A record that left the page, or another period, lets go of it.
            if (held && (!rowOf(held.key) || next.view !== before.view || next.date !== before.date)) hold(null);
            else redraw();
        },
        destroy: () => {
            listened.abort();
            stopHolding();
            stopRefocus();
            observer.disconnect();
            redrawn.disconnect();
            drawing?.destroy();
            drawing = undefined;
        },
    };
}

function element(tag: string, className: string, text = ''): HTMLElement {
    const made = document.createElement(tag);
    made.className = className;
    made.textContent = text;
    return made;
}

// The time of day, on the browser's own clock unless a zone is named.
function clockOf(locale: string, timeZone?: string): (at: Date) => string {
    return new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit', timeZone }).format;
}

function shadeWords(start: string, end: string, allDay: boolean, locale: string): string {
    if (!allDay) return spanWords({ start: '', withoutTimezone: true }, { start, end }, 'UTC', locale);
    const last = addDays(end, -1);
    return spanWords({ start: '', withoutTime: true }, { start, end: last === start ? null : last }, 'UTC', locale);
}

// The day on the browser's own clock, as the grid hands it over.
function dateOf(day: Date): string {
    const pad = (part: number) => String(part).padStart(2, '0');
    return `${day.getFullYear()}-${pad(day.getMonth() + 1)}-${pad(day.getDate())}`;
}

const stepOf = ({ days, seconds }: Moved) => ({ minutes: days * 24 * 60 + seconds / 60 });
