import type { Broadcasting, FormField } from '@halogenhq/core';
import { createRecordPresence, type PresenceSnapshot, type RecordPresence } from '@halogenhq/core/realtime';
import { useEffect, useEffectEvent, useState, useSyncExternalStore } from 'react';
import { realtime } from '@/lib/realtime';

export type Presence = PresenceSnapshot &
    Pick<RecordPresence, 'member'> & {
        // `null` leaves the field that the user was in.
        focus: (name: string | null) => void;
    };

// Who else has the record open and the field each of them is in, from core's `createRecordPresence`, which joins the
// record's presence channel and leaves it with the page.
export function useFieldFocus(
    broadcasting: Broadcasting | null | undefined,
    channel: string | null | undefined,
    fields: FormField[],
): Presence {
    const [presence] = useState(() => createRecordPresence(realtime));
    const { members, focusedOn } = useSyncExternalStore(presence.subscribe, presence.getSnapshot, presence.getSnapshot);

    // Each visit brings the settings anew, which leave the channel joined while they name the same server.
    const server = broadcasting?.key;
    const join = useEffectEvent((name: string) => presence.join(broadcasting!, name));
    useEffect(() => (server && channel ? join(channel) : undefined), [server, channel]);

    return { members, focusedOn, member: presence.member, focus: (name) => presence.focus(fields, name) };
}

// A field, or the group of controls of one such as a radio's.
const FIELD = '[data-slot="field"], [data-slot="field-set"]';

// The nearest field around `target` whose heading names one of `names` by its control's id (`data-field-control`), so
// that a field of a repeater's item tells the repeater's own name. A heading precedes its field's control, so the first
// heading in a field's box is its own.
export function fieldOf(target: Element, root: Element, names: ReadonlySet<string>): string | null {
    for (
        let node = target.closest(FIELD);
        node && root.contains(node);
        node = node.parentElement?.closest(FIELD) ?? null
    ) {
        const id = node.querySelector('[data-field-control]')?.getAttribute('data-field-control');
        if (id && names.has(id)) return id;
    }
    return null;
}
