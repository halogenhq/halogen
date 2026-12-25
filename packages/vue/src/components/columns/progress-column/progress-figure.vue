<script setup lang="ts">
import { formatNumber } from '@halogenhq/core';
import { progressBar, type ProgressFormat } from '@halogenhq/core/progress';
import { isBlank } from '@halogenhq/core/table';
import { Progress, ProgressValue } from '@ui-sdk/vue/progress';
import { computed, type HTMLAttributes } from 'vue';
import { Placeholder } from '@/components/columns/placeholder';
import { BarTrack } from '@/components/patterns/progress-bar';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The bar comes before its text, which keeps the bars of a list in line whatever their figures. Screen readers read the
// text as the bar's value, so the visible one is hidden from them. The text alone takes the baseline, which keeps it on
// the line of its row or of its label.
const {
    format,
    value,
    max,
    label,
    placeholder,
    class: className,
} = defineProps<{
    format: ProgressFormat;
    value: unknown;
    max: unknown;
    label: string;
    placeholder?: string | null;
    // The bar's.
    class?: HTMLAttributes['class'];
}>();

const t = useTranslator();
const locale = useFormattingLocale();
const written = (number: unknown) => formatNumber(number, { locale: locale.value }) ?? String(number);
const bar = computed(() => progressBar(value, max, format));
const text = computed(() => t('values.progress', { value: written(value), max: written(max) }));
</script>

<template>
    <Placeholder v-if="isBlank(value)" :text="placeholder" />
    <span v-else-if="!bar" class="tabular-nums">{{ written(value) }}</span>
    <Progress
        v-else
        :value="bar.value"
        :max="bar.max"
        :aria-label="label"
        :get-value-label="() => text"
        class="inline-flex items-baseline gap-2"
    >
        <BarTrack :color="bar.color" :class="cn('shrink-0 self-center', className)" />
        <ProgressValue class="whitespace-nowrap tabular-nums">{{ text }}</ProgressValue>
    </Progress>
</template>
