import { LIST_NAME } from './list-focus';
import { afterWrites } from './writes';

// Where the user opened an action's modal from: its trigger, with the trigger's record, the list that holds it and the
// record's place among the list's records, which a run may take away.
export type Origin = {
    trigger: HTMLElement | null;
    scope: HTMLElement | null;
    list: HTMLElement | null;
    index: number;
};

export const NOWHERE: Origin = { trigger: null, scope: null, list: null, index: -1 };

// A record's row or card, which carries its route key, in the list's region.
const RECORD = '[data-record-row]';
const LIST = '[data-halogen-table]';

export function originOf(trigger: HTMLElement | null): Origin {
    const scope = trigger?.closest<HTMLElement>(RECORD) ?? null;
    const list = scope?.closest<HTMLElement>(LIST) ?? null;
    const records = list?.querySelectorAll(RECORD);
    return { trigger, scope, list, index: records ? Array.prototype.indexOf.call(records, scope) : -1 };
}

// The trigger, or where the focus goes once it is gone, as a menu's item is by the time the modal closes.
export function finalFocus(origin: Origin): HTMLElement | null {
    return origin.trigger?.isConnected ? origin.trigger : nearest(origin);
}

// Takes back the focus that the page dropped as the run took the trigger away, unless the user has moved it or the list
// has gone, and again once the run's writes have drawn the records anew.
export function restoreFocus(origin: Origin): void {
    refocus(origin);
    if (origin.scope) void afterWrites().then(() => requestAnimationFrame(() => refocus(origin)));
}

function refocus(origin: Origin) {
    if (document.activeElement !== document.body || origin.list?.isConnected === false) return;
    nearest(origin)?.focus();
}

// The first control of the trigger's record, or of the one now at its place, which followed the one that went, or else
// the last, or else the list's name.
function nearest({ scope, list, index }: Origin): HTMLElement | null {
    const name = (within: Element | null) => within?.querySelector<HTMLElement>(LIST_NAME) ?? null;
    if (scope?.isConnected) return firstControl(scope) ?? name(list);
    const records = list ?? document.querySelector<HTMLElement>(`${LIST}:has(${LIST_NAME})`);
    if (!records) return null;
    const rows = records.querySelectorAll<HTMLElement>(RECORD);
    const row = index >= 0 ? rows[Math.min(index, rows.length - 1)] : undefined;
    return (row && firstControl(row)) ?? name(records);
}

// The row itself when the keyboard moves along the rows, or else its link to its record, or else its first control.
function firstControl(row: HTMLElement) {
    if (row.hasAttribute('tabindex')) return row;
    return (
        row.querySelector<HTMLElement>('a[href]:not([tabindex="-1"])') ??
        row.querySelector<HTMLElement>('button:not([disabled]), [tabindex="0"]')
    );
}
