<script setup lang="ts">
import { readJson, removeStorage, writeJson } from '@halogenhq/core';
import { PauseIcon, PlayIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import { useBrowserState } from '@/lib/use-hydrated';
import { usePolling } from '@/lib/use-polling';

const { interval, only, reset, toggle, storageKey, held } = defineProps<{
    // In milliseconds.
    interval: number;
    only: string[];
    // The props of `only` that a reload replaces rather than joins.
    reset?: string[];
    // The browser keeps the viewer's pause under `storageKey` (D22).
    toggle: boolean;
    storageKey: string;
    // As a list that scrolls infinitely holds it back past its first page.
    held: boolean;
}>();
const t = useTranslator();
const paused = useBrowserState(
    () => false,
    () => toggle && readJson(storageKey, 'text') === 'paused',
);

usePolling(
    interval,
    () => ({ only, reset }),
    () => !paused.value && !held,
);

function flip() {
    paused.value = !paused.value;
    if (paused.value) writeJson(storageKey, 'paused', 'text');
    else removeStorage(storageKey);
}
const label = computed(() => t(paused.value ? 'table.polling.resume' : 'table.polling.pause'));
</script>

<template>
    <Tooltip v-if="toggle">
        <TooltipTrigger>
            <template #render="{ props, children }">
                <Button variant="outline" size="icon" :aria-label="label" v-bind="props" @click="flip">
                    <component :is="children" />
                </Button>
            </template>
            <PlayIcon v-if="paused" aria-hidden="true" />
            <PauseIcon v-else aria-hidden="true" />
        </TooltipTrigger>
        <TooltipContent>{{ label }}</TooltipContent>
    </Tooltip>
</template>
