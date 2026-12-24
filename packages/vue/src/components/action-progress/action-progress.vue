<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { usePolling } from '@/lib/use-polling';
import { isGoing, PROP } from './run';
import QueuedRun from './queued-run.vue';

// How often the runs reload in a panel that doesn't broadcast, in milliseconds.
const POLLING_INTERVAL = 3000;

// The runs stay until a run's notification sums them up. In a panel that broadcasts, the prop is live and each chunk's
// job refreshes it; otherwise the runs reload alone while one of them goes on. The page reloads what it shows once a
// run ends, all but the runs, which keep the one that ended until the next visit.
const t = useTranslator();
const panel = usePanel();
const page = usePage();
const runs = computed(() => page.props.queuedRuns ?? []);
usePolling(
    POLLING_INTERVAL,
    () => ({ only: [PROP] }),
    () => runs.value.some(isGoing) && !panel.value.broadcasting,
);
</script>

<template>
    <ul
        v-if="runs.length > 0"
        data-action-progress=""
        :aria-label="t('actions.queued.running')"
        class="flex flex-col gap-2 border-b bg-muted/40 px-4 py-2 sm:px-6 xl:px-8"
    >
        <QueuedRun v-for="run in runs" :key="run.id" :run="run" />
    </ul>
</template>
