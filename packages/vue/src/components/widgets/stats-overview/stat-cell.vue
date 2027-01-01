<script setup lang="ts">
import { chartColor, colorClass, type Stat } from '@halogenhq/core';
import { comparisonChange } from '@halogenhq/core/chart';
import { replaceValues } from '@halogenhq/core/formatted-value';
import { hasLine } from '@halogenhq/core/grid';
import { progressBar } from '@halogenhq/core/progress';
import { computed } from 'vue';
import RangePicker from './range-picker.vue';
import StatComparison from './stat-comparison.vue';
import { TREND_COLORS } from './trend-colors';
import { useWritten } from './use-written';
import WidgetLink from './widget-link.vue';
import Icon from '@/components/icon.vue';
import { ProgressBar } from '@/components/patterns/progress-bar';
import Sparkline from '@/components/patterns/sparkline.vue';
import type { WidgetReload } from '@/components/widgets/widget-reload';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// Every figure has the same rows, whatever it shows, so that a row of them lines up: the label with the range picker at
// its end, the value with its sparkline, the bar toward its target, then the comparison and the description. One that
// links stretches its label's link over itself, under the picker, since a link holds no control.
const { stat } = defineProps<{ stat: Stat; figure: Stat['value']; isLineUnder: boolean; reload?: WidgetReload }>();

const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const written = useWritten();

const bar = computed(
    () => stat.progress && progressBar(stat.value, stat.progress.maxValue, { ...stat.progress, color: stat.color }),
);
const max = computed(() => bar.value && (written(stat, stat.progress?.maxValue) ?? String(bar.value.max)));
const description = computed(
    () =>
        stat.description &&
        replaceValues(stat.description, stat.descriptionValues, {
            locale: locale.value,
            timeZone: timeZone.value,
        }),
);
const descriptionColor = computed(() => stat.descriptionColor ?? stat.color);
const change = computed(() => (stat.comparison ? comparisonChange(stat.comparison, { locale: locale.value }) : null));
// A compared figure's line follows its comparison, so that it never rises in green over a fall.
const lineColor = computed(
    () => stat.chartColor ?? (change.value ? (TREND_COLORS[change.value.direction] ?? 'gray') : stat.color),
);
</script>

<template>
    <div
        data-halogen-stat=""
        :class="
            cn(
                'flex h-full flex-col gap-1.5 ps-4 pe-2 pt-3 pb-4 @md:pe-4',
                stat.url && 'relative has-[a:hover]:bg-muted/50',
            )
        "
    >
        <div>
            <div class="flex min-h-7 items-center gap-2">
                <div role="term" class="flex min-w-0 flex-1 items-center gap-2 font-medium text-muted-foreground">
                    <Icon v-if="stat.icon" :name="stat.icon" aria-hidden="true" class="size-4 shrink-0" />
                    <WidgetLink
                        v-if="stat.url"
                        :href="stat.url"
                        class="min-w-0 flex-1 outline-none after:absolute after:inset-0 focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset"
                    >
                        {{ stat.label }}
                    </WidgetLink>
                    <template v-else>{{ stat.label }}</template>
                </div>
                <div
                    v-if="reload && stat.ranges && stat.range"
                    class="relative z-1 ms-auto -me-0.75 shrink-0 @md:-me-2.75"
                >
                    <RangePicker :label="stat.label" :range="stat.range" :ranges="stat.ranges" :reload="reload" />
                </div>
            </div>
            <!-- A sparkline beside its figure takes the room that the figure leaves. -->
            <div
                role="definition"
                :class="cn('mt-0.5 flex', isLineUnder ? 'flex-col' : 'items-end justify-between gap-4')"
            >
                <span
                    class="text-2xl/7 font-semibold tracking-tight wrap-anywhere tabular-nums @max-xs:text-xl/7 @2xl:text-[1.75rem]/8"
                    >{{ figure ?? '—'
                    }}<template v-if="max"
                        >{{ ' '
                        }}<span
                            class="inline-block max-w-full text-sm font-normal tracking-normal text-muted-foreground"
                            >{{ t('widgets.stats.target', { target: max }) }}</span
                        ></template
                    ></span
                >
                <Sparkline
                    v-if="stat.chart && hasLine(stat)"
                    :points="stat.chart"
                    :color="chartColor(lineColor, 0)"
                    :class="cn('max-w-45 pe-2 @md:pe-0', isLineUnder ? 'w-full' : 'min-w-0 flex-1')"
                />
            </div>
        </div>
        <ProgressBar
            v-if="bar"
            :value="bar.value"
            :max="bar.max"
            :color="bar.color"
            :label="stat.label"
            :value-text="t('values.progress', { value: String(figure), max: String(max) })"
        />
        <div v-if="change || description" class="flex flex-col gap-1 text-xs">
            <StatComparison v-if="stat.comparison" :comparison="stat.comparison" :range="stat.range" />
            <p
                v-if="description"
                :class="
                    cn(
                        'flex items-center gap-1',
                        descriptionColor ? colorClass(descriptionColor, 'text') : 'text-muted-foreground',
                    )
                "
            >
                <Icon
                    v-if="stat.descriptionIcon"
                    :name="stat.descriptionIcon"
                    aria-hidden="true"
                    class="size-3.5 shrink-0"
                />
                {{ description }}
            </p>
        </div>
    </div>
</template>
