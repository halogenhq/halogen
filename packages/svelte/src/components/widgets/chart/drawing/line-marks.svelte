<script lang="ts">
    import { Spline } from 'layerchart/svg';
    import type { CartesianLayout } from './cartesian-layout';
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
