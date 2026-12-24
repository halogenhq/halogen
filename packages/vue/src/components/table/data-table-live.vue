<script setup lang="ts">
import { isWriting, RECORDS_CHANGED, type RecordsChanged } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { RefreshCwIcon } from '@lucide/vue';
import { onBeforeUnmount, onMounted, shallowRef, watchPostEffect } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// The least time between two reloads that changes make, as the server throttles the live props that Inertia reloads.
const THROTTLE = 2000;

// Unless the table refreshes on its own, a change's reload waits for the user, so the rows don't move under them, and
// the list reloads the page's other props that the change feeds itself, such as the navigation's badges.
const { resource, auto, only, reset } = defineProps<{
    resource: string;
    // A change reloads the list, rather than waiting for the user.
    auto: boolean;
    only: string[];
    // The props of `only` that the refresh replaces rather than joins.
    reset?: string[];
}>();
const t = useTranslator();
const changed = shallowRef<ReadonlySet<string>>(new Set());

watchPostEffect((onCleanup) => {
    const { list, isAuto, own, replaced } = { list: resource, isAuto: auto, own: only, replaced: reset };
    if (isAuto && !replaced) return;
    let last = 0;
    let arrivals = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const others = new Set<string>();
    const off = router.on('live', ({ detail }) => {
        if (!detail.props.some((prop) => own.includes(prop))) return;
        const change = detail.payload as Partial<RecordsChanged>;
        const isWrite = detail.event === RECORDS_CHANGED;
        if (isWrite && change.resource !== list) return;
        for (const prop of detail.props) if (!own.includes(prop)) others.add(prop);
        if (!isAuto) {
            // A host's event names no record, so each one counts.
            const keys = isWrite ? (change.keys ?? []).map(String) : [`${detail.event}#${++arrivals}`];
            changed.value = new Set([...changed.value, ...keys]);
            if (others.size === 0) return false;
        }
        timer ??= setTimeout(
            () => {
                timer = undefined;
                // A write in flight brings the page's other props itself.
                const props = [...(isAuto ? own : []), ...(isWriting() ? [] : others)];
                others.clear();
                if (props.length === 0) return;
                last = Date.now();
                router.reload({ only: props, ...(isAuto && { reset: replaced }), preserveErrors: true });
            },
            Math.max(0, last + THROTTLE - Date.now()),
        );
        return false;
    });
    onCleanup(() => {
        off();
        clearTimeout(timer);
    });
});
let stop: (() => void) | undefined;
onMounted(() => {
    stop = router.on('finish', ({ detail: { visit } }) => {
        if (visit.completed && (visit.only.length === 0 || visit.only.includes('records'))) changed.value = new Set();
    });
});
onBeforeUnmount(() => stop?.());
</script>

<template>
    <Button v-if="changed.size > 0" variant="outline" @click="router.reload({ only, reset })">
        <RefreshCwIcon aria-hidden="true" />
        {{ t('table.live.updated', { count: changed.size }) }} · {{ t('table.live.refresh') }}
    </Button>
</template>
