import type { Broadcasting, FormField } from '@halogenhq/core';
import { createRecordPresence, type PresenceSnapshot, type RecordPresence } from '@halogenhq/core/realtime';
import { untrack } from 'svelte';
import { realtime } from '@/lib/realtime';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

export type Presence = {
    snapshot: Current<PresenceSnapshot>;
    member: RecordPresence['member'];
    // `null` leaves the field that the user was in.
    focus: (name: string | null) => void;
};

// Who else has the record open and the field each of them is in, from core's `createRecordPresence`, which joins the
// record's presence channel and leaves it with the page.
export function useFieldFocus(
    broadcasting: () => Broadcasting | null | undefined,
    channel: () => string | null | undefined,
    fields: () => FormField[],
): Presence {
    const presence = createRecordPresence(realtime);
    const snapshot = useSnapshot(presence, (state) => state);

    // Each visit brings the settings anew, which leave the channel joined while they name the same server.
    const server = $derived(broadcasting()?.key);
    const name = $derived(channel());
    $effect(() => {
        const joined = name;
        if (server && joined) return untrack(() => presence.join(broadcasting()!, joined));
    });

    return { snapshot, member: presence.member, focus: (name) => presence.focus(name === null ? [] : fields(), name) };
}
