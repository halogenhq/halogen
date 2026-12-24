<script setup lang="ts">
import { chartColor, formatNumber, type Color } from '@halogenhq/core';
import { sparkline } from '@halogenhq/core/sparkline';
import { computed } from 'vue';
import { Placeholder } from '@/components/columns/placeholder';
import Sparkline from '@/components/patterns/sparkline.vue';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { value, color, placeholder } = defineProps<{ value: unknown; color?: Color; placeholder?: string | null }>();

const t = useTranslator();
const locale = useFormattingLocale();
const line = computed(() => sparkline(value));
const written = (number: number) => formatNumber(number, { locale: locale.value }) ?? String(number);
</script>

<template>
    <Placeholder v-if="!line" :text="placeholder" />
    <Sparkline
        v-else
        :points="line.points"
        :color="chartColor(color ?? 'primary', 0)"
        :label="t('values.sparkline', { min: written(line.min), max: written(line.max), last: written(line.last) })"
    />
</template>
