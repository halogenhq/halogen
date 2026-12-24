import type { FormStore } from '@halogenhq/core';
import { createLiveRecord, type RecordChange } from '@halogenhq/core/realtime';
import { toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue';
import type { Presence } from '@/lib/use-field-focus';
import { useFormSelector } from '@/lib/use-form-store';
import { useSnapshot } from '@/lib/use-snapshot';

// The last write that another user made of the edit page's record, whose saves core's `createLiveRecord` merges into
// the form.
export function useLiveRecord(
    store: FormStore,
    resource: MaybeRefOrGetter<string>,
    { member }: Presence,
): Readonly<Ref<RecordChange | null>> {
    const live = createLiveRecord(store);
    const merges = useFormSelector(store, (form) => form.isEditing);
    watch(
        [merges, () => toValue(resource)],
        ([isMerging, slug], _, onCleanup) => {
            if (isMerging) onCleanup(live.follow(slug, member));
        },
        { flush: 'post', immediate: !import.meta.env.SSR },
    );
    return useSnapshot(live, (change) => change);
}
