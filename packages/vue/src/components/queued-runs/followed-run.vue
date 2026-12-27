<script setup lang="ts">
import { queuedRuns, type Translator } from '@halogenhq/core';
import { useSnapshot } from '@/lib/use-snapshot';
import RunProgress from './run-progress.vue';

// It reads the run by itself, as a toast that changes is announced again.
const { id, t } = defineProps<{ id: string; t: Translator }>();
const run = useSnapshot(queuedRuns, (runs) => runs.find((run) => run.id === id));
</script>

<template>
    <RunProgress v-if="run" :run="run" :t="t" />
</template>
