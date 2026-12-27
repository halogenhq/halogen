<script setup lang="ts">
import { characterCount } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Turns red past `max`.
const { value, max } = defineProps<{ value?: unknown; max?: number | null }>();
const t = useTranslator();
const count = computed(() => characterCount(value as FormDataConvertible));
</script>

<template>
    <span
        :dir="max == null ? undefined : 'ltr'"
        :class="cn('ms-auto shrink-0 tabular-nums', max != null && count > max && 'text-destructive')"
        >{{
            max == null
                ? t('forms.fields.character_count', { count })
                : t('forms.fields.character_count_max', { count, max })
        }}</span
    >
</template>
