<script setup lang="ts">
import type { ColorEntry } from '@halogenhq/core';
import { colorsOf } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import { ColorSwatches } from '@/components/columns/color-column';
import { NARROW_VALUES } from '@/components/columns/image-column';
import { cn } from '@/lib/cn';

const { component, value } = defineProps<{ component: ColorEntry; value: unknown }>();

const colors = computed(() => colorsOf(value));
</script>

<template>
    <p v-if="!colors.length" class="text-sm text-muted-foreground">{{ component.placeholder ?? '—' }}</p>
    <div v-else :class="cn('flex min-h-5 items-center text-foreground', NARROW_VALUES)">
        <ColorSwatches :colors="colors" :wrap="component.wrap" />
    </div>
</template>
