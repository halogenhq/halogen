<script setup lang="ts">
import { CurveType } from '@unovis/ts';
import { VisAxis, VisLine, VisXYContainer } from '@unovis/vue';
import {
    ChartContainer,
    ChartCrosshair,
    ChartLegendContent,
    ChartTooltip,
    ChartTooltipContent,
    componentToString,
} from '@/components/ui/chart';
import { config, months } from './chart';

type Month = (typeof months)[number];
const month = (at: number | Date) => months[Number(at)]?.month ?? '';
const template = componentToString(config, ChartTooltipContent, { labelFormatter: month });
</script>

<template>
    <div class="p-6">
        <ChartContainer :config="config" class="max-w-lg">
            <VisXYContainer :data="months">
                <VisLine
                    :x="(month: Month) => month.at"
                    :y="[(month: Month) => month.reads, (month: Month) => month.shares]"
                    :color="['var(--color-reads)', 'var(--color-shares)']"
                    :curve-type="CurveType.Linear"
                    :line-width="1"
                />
                <VisAxis type="y" :tick-format="() => ''" :num-ticks="5" :tick-line="false" :domain-line="false" />
                <VisAxis
                    type="x"
                    :tick-format="month"
                    :num-ticks="4"
                    :tick-line="false"
                    :domain-line="false"
                    :grid-line="false"
                />
                <ChartTooltip />
                <ChartCrosshair :template="template" :color="['var(--color-reads)', 'var(--color-shares)']" />
            </VisXYContainer>
            <ChartLegendContent />
        </ChartContainer>
    </div>
</template>
