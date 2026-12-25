<script lang="ts">
    import type { CartesianLayout } from '@halogenhq/core/chart-layout';
    import { Spline } from 'layerchart/svg';
    import { CURVES, type Curve } from './curves';
    import type { Place } from './place';

    let { layout, marks, curve }: { layout: CartesianLayout; marks: string[]; curve: Curve } = $props();

    const lines = $derived(
        layout.series.map(({ key, index, isProgress, spans }) => ({
            key,
            places: spans.map((span, row): Place => ({
                x: layout.categoryAt(row),
                y: span && layout.valueAt(span.to),
            })),
            color: marks[index],
            dash: isProgress ? '4 4' : undefined,
        })),
    );
</script>

{#each lines as line (line.key)}
    <Spline
        data={line.places}
        x="x"
        y="y"
        defined={({ y }: Place) => y !== undefined}
        curve={CURVES[curve]}
        stroke={line.color}
        strokeWidth={2}
        stroke-dasharray={line.dash}
    />
{/each}
