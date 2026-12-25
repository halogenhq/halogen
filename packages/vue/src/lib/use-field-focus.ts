import type { Broadcasting, FormField } from '@halogenhq/core';
import { createRecordPresence, type PresenceSnapshot, type RecordPresence } from '@halogenhq/core/realtime';
import { toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue';
import { realtime } from '@/lib/realtime';
import { useSnapshot } from '@/lib/use-snapshot';

export type Presence = {
    snapshot: Readonly<Ref<PresenceSnapshot>>;
    member: RecordPresence['member'];
    // `null` leaves the field that the user was in.
    focus: (name: string | null) => void;
};

// Who else has the record open and the field each of them is in, from core's `createRecordPresence`, which joins the
// record's presence channel and leaves it with the page.
export function useFieldFocus(
    broadcasting: MaybeRefOrGetter<Broadcasting | null | undefined>,
    channel: MaybeRefOrGetter<string | null | undefined>,
    fields: MaybeRefOrGetter<FormField[]>,
): Presence {
    const presence = createRecordPresence(realtime);
    const snapshot = useSnapshot(presence, (state) => state);

    // Each visit brings the settings anew, which leave the channel joined while they name the same server.
    watch(
        [() => toValue(broadcasting)?.key, () => toValue(channel)],
        ([server, name], _, onCleanup) => {
            if (server && name) onCleanup(presence.join(toValue(broadcasting)!, name));
        },
        { flush: 'post', immediate: !import.meta.env.SSR },
    );

    return { snapshot, member: presence.member, focus: (name) => presence.focus(toValue(fields), name) };
}
