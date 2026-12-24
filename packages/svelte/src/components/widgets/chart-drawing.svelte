<script lang="ts">
    import { ChartContainer } from '@/components/ui/chart';
    import CartesianChart from './chart/drawing/cartesian-chart.svelte';
    import PointsChart from './chart/drawing/points-chart.svelte';
    import type { DrawingProps } from './chart/drawing/props';
    import RadarChart from './chart/drawing/radar-chart.svelte';
    import SlicedChart from './chart/drawing/sliced-chart.svelte';
    import { useBox } from './chart/drawing/use-box.svelte';

    // The registry's chart of each of the schema's types. LayerChart draws the marks, but for a radar's, which it has none of.
    // The axes and the keyboard are the drawing's own, so that the labels keep the places of the React renderer's.
    let props: DrawingProps = $props();

    const box = useBox();
    const Drawing = $derived.by(() => {
        switch (props.data.type) {
            case 'pie':
            case 'doughnut':
            case 'polarArea':
                return SlicedChart;
            case 'scatter':
            case 'bubble':
                return PointsChart;
            case 'radar':
                return RadarChart;
            default:
                return CartesianChart;
        }
    });
</script>

<!-- The ring stands in for the outline of the drawing, which the keyboard reaches. -->
<ChartContainer
    class="aspect-auto size-full rounded-md has-focus-visible:ring-2 has-focus-visible:ring-ring"
    config={{}}
>
    <div class="relative min-h-0 flex-1" {@attach box.attach}>
        <Drawing {...props} size={box.size} measure={box.measure} />
    </div>
</ChartContainer>
