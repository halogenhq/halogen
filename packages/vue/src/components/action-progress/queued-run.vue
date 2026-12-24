<script setup lang="ts">
import type { QueuedRun } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { announce } from '@ui-sdk/core';
import { computed, watch } from 'vue';
import { Button } from '@/components/patterns/button';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { useTranslator } from '@/lib/i18n';
import { toastErrors } from '@/lib/writes';
import { isGoing, PROP } from './run';

const { run } = defineProps<{ run: QueuedRun }>();
const t = useTranslator();
const going = computed(() => isGoing(run));
// Only an import that failed can be tried again.
const state = computed(() => {
    if (run.isCancelled) return t(run.retryUrl ? 'imports.failed.state' : 'actions.queued.stopped');
    return run.isFinished ? t('actions.queued.done') : t('actions.queued.progress', { progress: run.progress });
});
// An action on no record, such as a page's, runs on none.
const title = computed(() =>
    run.records > 0 ? t('actions.queued.records', { label: run.label, count: run.records }) : run.label,
);

// A run that ends or stops while the page shows it says so; one that had ended before says nothing.
watch(going, (isGoingOn) => {
    if (isGoingOn) return;
    announce(`${title.value}: ${state.value}`);
    router.reload({ except: [PROP] });
});

const cancel = () => router.delete(run.cancelUrl, { preserveScroll: true, preserveState: true, only: [PROP] });
const retry = (url: string) => router.post(url, {}, { preserveScroll: true, onError: toastErrors });
</script>

<template>
    <li class="flex items-center gap-3 text-sm">
        <span class="min-w-0 flex-1 truncate font-medium">{{ title }}</span>
        <ProgressBar :value="run.progress" :label="title" :value-text="state" class="w-32 shrink-0" />
        <span aria-hidden="true" class="w-24 shrink-0 text-muted-foreground tabular-nums">{{ state }}</span>
        <Button
            v-if="going"
            variant="ghost"
            size="sm"
            :aria-label="t('actions.queued.cancel', { label: run.label })"
            @click="cancel"
        >
            {{ t('actions.cancel') }}
        </Button>
        <Button
            v-if="run.retryUrl"
            variant="ghost"
            size="sm"
            :aria-label="t('actions.queued.retry', { label: run.label })"
            @click="retry(run.retryUrl)"
        >
            {{ t('imports.failed.retry') }}
        </Button>
    </li>
</template>
