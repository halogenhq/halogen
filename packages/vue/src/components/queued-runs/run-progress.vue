<script setup lang="ts">
import { runState, runTitle, type QueuedRun, type Translator } from '@halogenhq/core';
import { ProgressBar } from '@/components/patterns/progress-bar';

const { run, t } = defineProps<{ run: QueuedRun; t: Translator }>();
</script>

<template>
    <p v-if="run.progress === undefined || run.isCancelled" class="text-sm text-muted-foreground">
        {{ runState(run, t) }}
    </p>
    <div v-else class="flex h-5 items-center gap-3">
        <ProgressBar
            :value="run.progress"
            :label="runTitle(run, t)"
            :value-text="t('actions.queued.progress', { progress: run.progress })"
            class="min-w-0 flex-1"
        />
        <span aria-hidden="true" class="text-sm text-muted-foreground tabular-nums">
            {{ t('actions.queued.progress', { progress: run.progress }) }}
        </span>
    </div>
</template>
