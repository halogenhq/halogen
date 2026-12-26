import { rememberRecord, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent } from 'react';

export function useRecentRecordTracking() {
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    const remember = useEffectEvent(() => rememberRecord(page));
    useEffect(() => remember(), [page.component, page.url]);
}
