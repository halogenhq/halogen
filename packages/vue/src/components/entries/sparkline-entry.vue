<script setup lang="ts">
import type { SparklineEntry } from '@halogenhq/core';
import { SparklineFigure } from '@/components/columns/sparkline-column';

const { component, value } = defineProps<{ component: SparklineEntry; value: unknown }>();
</script>

<template>
    <div class="flex text-sm text-foreground">
        <SparklineFigure :value="value" :color="component.color" :placeholder="component.placeholder" class="w-48" />
    </div>
</template>
