<script lang="ts">
    import type { CartesianLayout } from '@halogenhq/core/chart-layout';
    import { Area } from 'layerchart/svg';
    import { CURVES, type Curve } from './curves';
    import type { Place } from './place';

    let { layout, marks, curve }: { layout: CartesianLayout; marks: string[]; curve: Curve } = $props();

    // An area runs over the buckets of its own, and breaks where a figure is missing.
    const areas = $derived(
        layout.series.map(({ key, index, isProgress, spans }) => ({
            key,
            places: spans.map((span, row): Place & { base: number } => ({
                x: layout.categoryAt(row),
                y: span && layout.valueAt(span.to),
                base: span ? layout.valueAt(span.from) : 0,
            })),
            color: marks[index],
            fillOpacity: isProgress ? 0 : 0.4,
            dash: isProgress ? '4 4' : undefined,
        })),
    );
</script>

{#each areas as area (area.key)}
    <Area
        data={area.places}
        x="x"
        y0="base"
        y1="y"
        defined={({ y }: Place) => y !== undefined}
        curve={CURVES[curve]}
        fill={area.color}
        fillOpacity={area.fillOpacity}
        line={{ stroke: area.color, strokeWidth: 1, 'stroke-dasharray': area.dash }}
    />
{/each}
