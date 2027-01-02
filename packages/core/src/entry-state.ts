import { type EntryComponent, isBuiltin } from './components';
import type { CustomEntry, EntryState } from './contract.gen';
import { splitList } from './format';
import { isObject } from './json';

// The entry as the record shows it: with the color, the icon and the tooltip that its closures give `values`, which an
// infolist's entry states carry, in place of its own.
/** @internal */
export function entryOnRecord<T extends EntryComponent | CustomEntry>(
    entry: T,
    value: unknown,
    values: Readonly<Record<string, unknown>> | undefined,
): T {
    const states = values?.$entries;
    const own = isObject(states) ? (states[entry.name] as EntryState | undefined) : undefined;
    if (!own) return entry;
    const shown: T = { ...entry, tooltip: own.tooltip ?? entry.tooltip };
    if (!isBuiltin(entry)) return shown;
    if (entry.component === 'TextEntry') return { ...shown, ...textOnRecord(entry, value, own) };
    if (entry.component === 'IconEntry') return { ...shown, ...iconOnRecord(entry, value, own) };
    return shown;
}

type Entry<Name> = Extract<EntryComponent, { component: Name }>;

// A badge holds the icon of its value. A list has one icon beside its items.
function textOnRecord(entry: Entry<'TextEntry'>, value: unknown, { color, icon }: EntryState) {
    const items =
        typeof value === 'string' && entry.separator
            ? splitList(value, entry.separator)
            : Array.isArray(value)
              ? value
              : [value];
    const one = items.length === 1;
    return {
        ...(color && { colors: [], color }),
        ...(icon && (one ? { icons: entry.badge ? [{ value: items[0], icon }] : [], icon } : { icon })),
    };
}

function iconOnRecord(entry: Entry<'IconEntry'>, value: unknown, { color, icon }: EntryState) {
    if (entry.boolean) {
        return {
            ...(color && { trueColor: color, falseColor: color }),
            ...(icon && { trueIcon: icon, falseIcon: icon }),
        };
    }
    const items: unknown[] = Array.isArray(value) ? value : [value];
    return {
        ...(color && { colors: items.map((item) => ({ value: item, color })) }),
        ...(icon && { icons: items.map((item) => ({ value: item, icon })) }),
    };
}
