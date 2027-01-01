import {
    afterVisits,
    ifMatch,
    keepPageOnRefusal,
    resourceCacheTag,
    type Resource,
    type RecordWrite,
} from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { toValue, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// What a layout of a list writes as the user moves a record in it.
export function useRecordWrite(resource: MaybeRefOrGetter<Resource>): (write: RecordWrite) => void {
    const t = useTranslator();
    return ({ method, url, version, data, optimistic, onAnswer }) =>
        void afterVisits().then(() =>
            router[method](url, data(), {
                headers: ifMatch(version?.()),
                preserveScroll: true,
                preserveState: true,
                invalidateCacheTags: resourceCacheTag(toValue(resource).slug),
                optimistic,
                onBeforeUpdate: onAnswer,
                onHttpException: keepPageOnRefusal(t, toast),
                onError: (errors) => toast({ status: 'danger', title: Object.values(errors)[0] ?? '' }),
            }),
        );
}
