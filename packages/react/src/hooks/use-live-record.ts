import type { FormStore } from '@halogenhq/core';
import { createLiveRecord, type RecordChange } from '@halogenhq/core/realtime';
import { useEffect, useState, useSyncExternalStore } from 'react';
import type { Presence } from '@/hooks/use-field-focus';
import { useFormSelector } from '@/hooks/use-form-store';

// The last write that another user made of the edit page's record, whose saves core's `createLiveRecord` merges into
// the form.
export function useLiveRecord(store: FormStore, resource: string, { member }: Presence): RecordChange | null {
    const [live] = useState(() => createLiveRecord(store));
    const merges = useFormSelector(store, (form) => form.isEditing);
    useEffect(() => (merges ? live.follow(resource, member) : undefined), [live, merges, resource, member]);
    return useSyncExternalStore(live.subscribe, live.getSnapshot, live.getSnapshot);
}
