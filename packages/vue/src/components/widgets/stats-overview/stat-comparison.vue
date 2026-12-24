<script lang="ts">
import { TrendingDownIcon, TrendingUpIcon } from '@lucide/vue';

const ICONS = { up: TrendingUpIcon, down: TrendingDownIcon, flat: null } as const;
</script>

<script setup lang="ts">
import { colorClass, type StatComparison, type StatRange } from '@halogenhq/core';
import { comparisonChange, comparisonMessage } from '@halogenhq/core/chart';
import { computed } from 'vue';
import { TREND_COLORS } from './trend-colors';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { comparison, range } = defineProps<{ comparison: StatComparison; range?: StatRange }>();

const t = useTranslator();
const locale = useFormattingLocale();
const change = computed(() => comparisonChange(comparison, { locale: locale.value }));
const tone = computed(() => change.value && TREND_COLORS[change.value.direction]);
const message = computed(() => comparisonMessage(comparison, range));
</script>

<template>
    <p v-if="change" :class="cn('flex items-center gap-1', tone ? colorClass(tone, 'text') : 'text-muted-foreground')">
        <component
            :is="ICONS[change.direction]"
            v-if="ICONS[change.direction]"
            aria-hidden="true"
            class="size-3.5 shrink-0"
        />
        {{ t(message.key, { ...message.replacements, change: change.text }) }}
    </p>
</template>
