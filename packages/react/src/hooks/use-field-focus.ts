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
