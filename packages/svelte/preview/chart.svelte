<script lang="ts">
    import { scalePoint } from 'd3-scale';
    import { LineChart } from 'layerchart';
    import { ChartContainer, ChartLegendContent, ChartTooltip, ChartTooltipContent } from '@/components/ui/chart';
    import { config, months } from './chart';

    const series = Object.entries(config).map(([key, { label }]) => ({ key, label, color: `var(--color-${key})` }));
</script>

<div class="p-6">
    <ChartContainer {config} class="max-w-lg">
        <LineChart
            data={months}
            x="month"
            xScale={scalePoint()}
            axis="x"
            {series}
            points={{ r: 3 }}
            padding={{ top: 4, right: 6, bottom: 60, left: 6 }}
        >
            {#snippet tooltip()}
                <ChartTooltip><ChartTooltipContent /></ChartTooltip>
            {/snippet}
            {#snippet legend()}<ChartLegendContent class="absolute inset-x-0 bottom-0" />{/snippet}
        </LineChart>
    </ChartContainer>
</div>
