<script setup lang="ts">
import { cancelRun, isGoing, runTitle } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { LoaderCircleIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import RunProgress from './run-progress.vue';

// Those that go on, above the notifications that those that ended left.
const t = useTranslator();
const page = usePage();
const going = computed(() => page.props.queuedRuns?.filter(isGoing) ?? []);
</script>

<template>
    <ul v-if="going.length > 0" :aria-label="t('actions.queued.running')">
        <li v-for="run in going" :key="run.id" class="flex gap-3 border-b px-4 py-3">
            <LoaderCircleIcon aria-hidden="true" class="mt-0.5 size-5 shrink-0 animate-spin text-muted-foreground" />
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <p class="text-sm font-medium wrap-anywhere">{{ runTitle(run, t) }}</p>
                <RunProgress :run="run" :t="t" />
            </div>
            <Button
                v-if="run.cancelUrl"
                variant="outline"
                size="sm"
                class="self-center"
                :aria-label="t('actions.queued.cancel', { label: run.label })"
                @click="cancelRun(run)"
            >
                {{ t('actions.cancel') }}
            </Button>
        </li>
    </ul>
</template>
