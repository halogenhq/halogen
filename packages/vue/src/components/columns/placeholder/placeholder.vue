<script lang="ts">
import { isBlankText } from '@halogenhq/core';

export function isBlank(value: unknown) {
    return (
        value === null ||
        value === undefined ||
        (typeof value === 'string' && isBlankText(value)) ||
        (Array.isArray(value) && value.length === 0)
    );
}
</script>

<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';

const { text } = defineProps<{ text?: string | null }>();

const t = useTranslator();
</script>

<template>
    <span class="text-muted-foreground">
        <template v-if="text">{{ text }}</template>
        <template v-else>
            <span aria-hidden="true">—</span>
            <span class="sr-only">{{ t('values.empty') }}</span>
        </template>
    </span>
</template>
