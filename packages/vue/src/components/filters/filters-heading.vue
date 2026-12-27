<script setup lang="ts">
import type { FilterValue } from '@halogenhq/core';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

const { values } = defineProps<{ values: Record<string, FilterValue> }>();
defineEmits<{ reset: [] }>();
defineSlots<{
    // The title.
    default: () => unknown;
    // On the heading's row, at its end.
    close?: () => unknown;
}>();

const t = useTranslator();
</script>

<template>
    <div class="flex min-h-8 items-center gap-2">
        <div class="me-auto"><slot /></div>
        <Button
            v-if="Object.keys(values).length > 0"
            variant="link"
            size="sm"
            class="text-destructive last:-me-2.75"
            @click="$emit('reset')"
        >
            {{ t('table.filters.reset') }}
        </Button>
        <slot name="close" />
    </div>
</template>
