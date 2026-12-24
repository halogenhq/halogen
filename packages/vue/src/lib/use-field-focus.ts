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
