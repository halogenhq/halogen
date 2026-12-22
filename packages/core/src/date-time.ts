import type { DateTimePicker } from './contract.gen';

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

export function wireOf({ date, time }: Parts, component: Held, zone: string) {
    if (date === null) return null;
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

export function steppedTimes(hoursStep: number, minutesStep: number, min?: string | null, max?: string | null) {
    const times: string[] = [];
    for (let hour = 0; hour < 24; hour += hoursStep) {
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

function wallTime(at: number, zone: string) {
    const format = new Intl.DateTimeFormat('en-US', {
        timeZone: zone,
        hourCycle: 'h23',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
    });
    const parts = Object.fromEntries(format.formatToParts(at).map((part) => [part.type, part.value]));
    return `${parts.year.padStart(4, '0')}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}:${parts.second}`;
}

function zoneOffset(at: number, zone: string) {
    const second = Math.floor(at / 1000) * 1000;
    return Date.parse(`${wallTime(second, zone)}Z`) - second;
}

// The offset is read again at the instant first found, so that a wall time across a daylight saving change lands on
// the zone's offset there.
function instant(wall: string, zone: string) {
    const asUtc = Date.parse(`${wall}Z`);
    if (Number.isNaN(asUtc)) return Number.NaN;
    return asUtc - zoneOffset(asUtc - zoneOffset(asUtc, zone), zone);
}

// The offset at the wall time `input`, or now for none.
function timeZone(input: string, zone: string, locale: string) {
    const parsed = input === '' ? Number.NaN : instant(input, zone);
    const format = new Intl.DateTimeFormat(locale, { timeZone: zone, timeZoneName: 'shortOffset' });
    const parts = format.formatToParts(Number.isNaN(parsed) ? Date.now() : parsed);
    const offset = parts.find((part) => part.type === 'timeZoneName')?.value;
    return { name: zone, offset: offset ?? zone };
}
