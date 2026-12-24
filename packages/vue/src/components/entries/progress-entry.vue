<script setup lang="ts">
import type { ProgressEntry } from '@halogenhq/core';
import { ownMaxValue } from '@halogenhq/core/progress';
import { ProgressFigure } from '@/components/columns/progress-column';

const { component, value, values } = defineProps<{
    component: ProgressEntry;
    value: unknown;
    values?: Readonly<Record<string, unknown>>;
}>();
</script>

<template>
    <div class="flex text-sm text-foreground">
        <ProgressFigure
            :format="component"
            :value="value"
            :max="(values && ownMaxValue(values, component.name)) ?? component.maxValue"
            :label="component.label"
            :placeholder="component.placeholder"
            class="w-32"
        />
    </div>
</template>
