import type { FormStore } from '@halogenhq/core';
import { createLiveRecord, type RecordChange } from '@halogenhq/core/realtime';
import { untrack } from 'svelte';
import type { Presence } from '@/lib/use-field-focus.svelte';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

// The last write that another user made of the edit page's record, whose saves core's `createLiveRecord` merges into
// the form.
export function useLiveRecord(
    store: FormStore,
    resource: () => string,
    { member }: Presence,
): Current<RecordChange | null> {
    const live = createLiveRecord(store);
    const merges = useFormSelector(store, (form) => form.isEditing);
    $effect(() => {
        const slug = resource();
        if (merges.current) return untrack(() => live.follow(slug, member));
    });
    return useSnapshot(live, (change) => change);
}
