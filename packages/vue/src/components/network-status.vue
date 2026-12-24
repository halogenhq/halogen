<script setup lang="ts">
import { toastTranslator } from '@halogenhq/core';
import { HttpNetworkError, type PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { WifiOffIcon } from '@lucide/vue';
import { onBeforeUnmount, onMounted } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { preloadToasts, toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';

// A write that the network fails offers no Retry, since repeating one isn't always safe; a form handles its own save's
// failure. A background reload, such as a poll's, fails quietly under the banner, and a prefetch is left to Inertia.
// The toasts' code loads ahead, while the network is there.
const t = useTranslator();
const online = useSnapshot(
    {
        subscribe(listener: () => void) {
            window.addEventListener('online', listener);
            window.addEventListener('offline', listener);
            return () => {
                window.removeEventListener('online', listener);
                window.removeEventListener('offline', listener);
            };
        },
        getSnapshot: () => typeof window === 'undefined' || navigator.onLine,
    },
    (isOnline) => isOnline,
);

// As the visit's request names it, without the hash.
function requestUrl(url: URL | string): string {
    const parsed = new URL(url, window.location.href);
    parsed.hash = '';
    return parsed.href;
}

const isWrite = ({ method }: PendingVisit) => method !== 'get';

const visits = new Set<PendingVisit>();
let stops: (() => void)[] = [];
onMounted(() => {
    preloadToasts();
    stops = [
        router.on('start', ({ detail: { visit } }) => {
            if (!visit.prefetch) visits.add(visit);
        }),
        router.on('finish', ({ detail: { visit } }) => {
            visits.delete(visit);
        }),
        router.on('networkError', ({ detail: { error } }) => {
            // The error names its request's URL alone, which a write may share with a reload of the page.
            const url = error instanceof HttpNetworkError ? error.url : undefined;
            const failed = [...visits].filter((visit) => requestUrl(visit.url) === url);
            const visit = failed.find(isWrite) ?? failed.at(-1);
            if (!visit) return;
            const t = toastTranslator();
            // Inertia sends an optimistic write as an async visit too.
            if (isWrite(visit)) {
                void toast({ status: 'danger', title: t('network.write_failed') });
                return false;
            }
            if (visit.async) return false;
            const { only, except, preserveState, preserveScroll, replace } = visit;
            void toast({
                status: 'danger',
                title: t('network.visit_failed'),
                duration: 'persistent',
                button: {
                    label: t('network.retry'),
                    onClick: () => router.visit(visit.url, { only, except, preserveState, preserveScroll, replace }),
                },
            });
            return false;
        }),
    ];
});
onBeforeUnmount(() => stops.forEach((stop) => stop()));
</script>

<template>
    <!-- Under the sticky top bar, by its height's token, so that it stays in view as the page scrolls. -->
    <div data-network-status="" role="status" class="sticky top-(--header-height) z-10">
        <p
            v-if="!online"
            class="flex items-center gap-2 border-b border-warning/40 bg-warning/10 px-4 py-2 text-sm text-warning-text sm:px-6 xl:px-8"
        >
            <WifiOffIcon aria-hidden="true" class="size-4 shrink-0" />
            {{ t('network.offline') }}
        </p>
    </div>
</template>
