/** @module @internal */

import type { DateTimePicker } from './contract.gen';
import { instant, wallTime } from './wall-time';

// How a date column holds its values: an instant unless either is set.
type Held = Pick<DateTimePicker, 'withoutTime' | 'withoutTimezone'>;

// An instant shows in the picker's zone and is UTC on the wire; a date or a wall time is the same text on both sides.
export type Parts = { date: string | null; time: string | null };

export const MIDNIGHT = '00:00:00';

export function partsOf(wire: string, component: Held, zone: string): Parts {
    const wall = component.withoutTime
        ? date(wire)
        : component.withoutTimezone
          ? wallTimeText(wire, 19)
          : local(wire, zone, 19);
    if (wall === '') return { date: null, time: null };
    return { date: wall.slice(0, 10), time: component.withoutTime ? null : wall.slice(11, 19) };
}

// `held` is the value that the field holds. It stays where `parts` are what it shows, which may be the second moment of a
// repeated time, or a day with a time behind it.
export function wireOf(parts: Parts, component: Held, zone: string, held = '') {
    const { date, time } = parts;
    if (date === null) return null;
    const shown = partsOf(held, component, zone);
    if (date === shown.date && (time && withSeconds(time)) === shown.time) return held;
    if (component.withoutTime) return date;
    const wall = `${date}T${withSeconds(time ?? MIDNIGHT)}`;
    return component.withoutTimezone ? wall : new Date(instant(wall, zone)).toISOString();
}

export function zoneNote(component: Held, parts: Parts, zone: string, locale: string) {
    return component.withoutTime || component.withoutTimezone ? null : timeZone(wallOf(parts), zone, locale);
}

export function withSeconds(time: string) {
    return time.length === 5 ? `${time}:00` : time.slice(0, 8);
}

export function steppedTimes(minutesStep: number, min?: string | null, max?: string | null) {
    const times: string[] = [];
    for (let hour = 0; hour < 24; hour++) {
        for (let minute = 0; minute < 60; minute += minutesStep) {
            const time = `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}:00`;
            if ((!min || time >= min) && (!max || time <= max)) times.push(time);
        }
    }
    return times;
}

export function nativeText(wire: string, component: Held, zone: string, length: number) {
    if (component.withoutTime) return date(wire);
    return component.withoutTimezone ? wallTimeText(wire, length) : local(wire, zone, length);
}

export function toWire(input: string, zoneless: boolean, zone: string) {
    if (input === '' || zoneless) return input;
    const at = instant(input, zone);
    return Number.isNaN(at) ? input : new Date(at).toISOString();
}

function wallOf({ date, time }: Parts) {
    return date === null ? '' : `${date}T${withSeconds(time ?? MIDNIGHT)}`;
}

// An instant's date in UTC, where a date without a time is stored.
function date(value: string) {
    return /^\d{4}-\d{2}-\d{2}/.test(value) ? value.slice(0, 10) : '';
}

function wallTimeText(value: string, length: number) {
    return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/.test(value) ? value.slice(0, length).padEnd(length, ':00') : '';
}

function local(value: string, zone: string, length: number) {
    const at = Date.parse(value);
    return value === '' || Number.isNaN(at) ? '' : wallTime(at, zone).slice(0, length);
}

// The offset at the wall time `input`, or now for none.
function timeZone(input: string, zone: string, locale: string) {
    const parsed = input === '' ? Number.NaN : instant(input, zone);
    const format = new Intl.DateTimeFormat(locale, { timeZone: zone, timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(parsed) ? Date.now() : parsed);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    return { name: zone, offset: offset ?? zone };
}

type TimeSegment = { key: string; type: string; text: string };

// The segments of a time input in runs: its digits, which read from left to right in every language, and its day period
// with the space beside it, which stands where the page's direction has it.
export function timeRuns<Segment extends TimeSegment>(segments: readonly Segment[]) {
    const runs: { key: string; dir?: 'ltr'; segments: Segment[] }[] = [];
    for (const segment of segments) {
        const dir = segment.type === 'dayPeriod' || segment.text.trim() === '' ? undefined : 'ltr';
        const last = runs.at(-1);
        if (last && last.dir === dir) last.segments.push(segment);
        else runs.push({ key: segment.key, dir, segments: [segment] });
    }
    return runs;
}

export function calendarProps(component: DateTimePicker, zone: string) {
    return {
        min: component.minDate ?? undefined,
        max: component.maxDate ?? undefined,
        unavailable: component.disabledDates?.length ? component.disabledDates : undefined,
        weekStartsOn: component.firstDayOfWeek ?? undefined,
        closeOnSelect: true,
        timeZone: component.withoutTime || component.withoutTimezone ? undefined : zone,
    };
}
