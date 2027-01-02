<script lang="ts">
    import { TICK_GAP, barAt, cartesianLayout, totalOf, type Point } from '@halogenhq/core/chart-layout';
    import { cartesianShape, isListed, markUrl } from '@halogenhq/core/chart-shape';
    import { useDirection, useTranslator } from '@/lib/i18n';
    import AreaMarks from './area-marks.svelte';
    import AxisLabel from './axis-label.svelte';
    import BarMarks from './bar-marks.svelte';
    import type { Hover, Tip } from './hover';
    import HoverLayer from './hover-layer.svelte';
    import LineMarks from './line-marks.svelte';
    import type { SizedProps } from './props';

    // Lines, areas and bars over the chart's labels. The value axis sits at the inline start, so a right-to-left page draws
    // its first label on the right. The line that leads to the bucket still in progress is dashed, to a hollow dot, over no
    // fill.
    let { data, name, groups, marks, partial, format, size, measure, withTotals = false }: SizedProps = $props();

    const t = useTranslator();
    const direction = useDirection();
    const rtl = $derived(direction.current === 'rtl');
    const isBars = $derived(data.type === 'bar');
    const shape = $derived(cartesianShape(data, { groups, marks, partial, withTotals }));
    const layout = $derived(
        cartesianLayout({
            chart: data,
            shape,
            size,
            rtl,
            measure,
            format,
            withTotals,
        }),
    );
    const plotEnd = $derived({
        x: layout.plot.left + layout.plot.width,
        y: layout.plot.top + layout.plot.height,
    });
    // Beside the plot, at the inline start.
    const axis = $derived(
        rtl
            ? ({ x: plotEnd.x + TICK_GAP, anchor: 'start' } as const)
            : ({ x: layout.plot.left - TICK_GAP, anchor: 'end' } as const),
    );
    const beside = $derived(shape.horizontal ? layout.categories : layout.values);
    const under = $derived(shape.horizontal ? layout.values : layout.categories);

    const last = $derived(data.labels.length - 1);
    const dots = $derived(
        isBars
            ? []
            : layout.series.flatMap(({ index, isProgress, spans }) => {
                  const end = spans[last];
                  if (!end || !(isProgress || shape.rows.length === 1)) return [];
                  const place = { cx: layout.categoryAt(last), cy: layout.valueAt(end.to) };
                  const hollow = { r: 4, fill: 'var(--card)', 'stroke-width': 2 };
                  return [
                      {
                          ...place,
                          ...(isProgress ? hollow : { r: 3, fill: marks[index] }),
                          stroke: marks[index],
                      },
                  ];
              }),
    );

    let hover = $state.raw<Hover>();
    function hoverOf(row: number, point?: Point): Hover {
        const { plot, categoryAt } = layout;
        const at = categoryAt(row);
        return shape.horizontal
            ? { row, x: point?.x ?? plot.left + plot.width / 2, y: at }
            : { row, x: at, y: point?.y ?? plot.top + plot.height / 2 };
    }
    function locate(point: Point): Hover | undefined {
        const row = layout.rowAt(point);
        if (row === undefined) return undefined;
        const bar = isBars ? barAt(layout, shape, withTotals, point) : undefined;
        return { ...hoverOf(row, point), url: bar && markUrl(data, bar.index, row) };
    }

    const active = $derived.by(() => {
        const row = hover?.row;
        if (row === undefined || isBars) return [];
        return layout.series.flatMap(({ index, spans }) => {
            const span = spans[row];
            return span ? [{ x: layout.categoryAt(row), y: layout.valueAt(span.to), color: marks[index] }] : [];
        });
    });
    const tip = $derived.by<Tip | undefined>(() => {
        const row = hover?.row;
        if (row === undefined || !shape.rows[row]) return undefined;
        const label = format.longLabel(data.labels[row]);
        const values = shape.rows[row];
        return {
            title: partial(row) ? t('widgets.chart.partial', { label }) : label,
            entries: layout.series
                .filter(({ key }) => values[key] != null && isListed(data, key, row))
                .map(({ key, index }) => ({
                    key,
                    label: data.datasets[index].label,
                    value: format.value(values[key]),
                    color: values.fill ?? marks[index],
                })),
        };
    });
</script>

<HoverLayer bind:hover {name} {size} plot={layout.plot} {tip} {locate} rows={data.labels.length} {rtl} {hoverOf}>
    {#if !withTotals}
        {#each layout.lines as line (line)}
            <line
                class="stroke-border/50"
                {...
                    shape.horizontal
                        ? { x1: line, x2: line, y1: layout.plot.top, y2: plotEnd.y }
                        : { x1: layout.plot.left, x2: plotEnd.x, y1: line, y2: line }
                }
            />
        {/each}
        {#each beside as tick (tick.value)}
            <AxisLabel category={shape.horizontal} x={axis.x} y={tick.at} text={tick.text} anchor={axis.anchor} />
        {/each}
    {:else}
        <line class="stroke-border" x1={layout.plot.left} x2={plotEnd.x} y1={plotEnd.y} y2={plotEnd.y} />
    {/if}
    {#each under as tick (tick.value)}
        <AxisLabel
            category={!shape.horizontal}
            x={tick.at}
            y={plotEnd.y + TICK_GAP}
            text={tick.text}
            anchor="middle"
            side="under"
        />
    {/each}
    {#if hover && isBars && !withTotals}
        <rect
            class="fill-muted"
            {...
                shape.horizontal
                    ? {
                          x: layout.plot.left,
                          y: hover.y - layout.band / 2,
                          width: layout.plot.width,
                          height: layout.band,
                      }
                    : {
                          x: hover.x - layout.band / 2,
                          y: layout.plot.top,
                          width: layout.band,
                          height: layout.plot.height,
                      }
            }
        />
    {/if}
    {#if isBars}
        <BarMarks {shape} {layout} {marks} {withTotals} />
    {:else if data.type === 'area'}
        <AreaMarks curve={data.curve ?? 'linear'} {layout} {marks} />
    {:else}
        <LineMarks curve={data.curve ?? 'linear'} {layout} {marks} />
    {/if}
    {#each dots as dot, index (index)}
        <circle {...dot} />
    {/each}
    {#if hover && (!isBars || withTotals)}
        <line class="stroke-border" x1={hover.x} x2={hover.x} y1={layout.plot.top} y2={plotEnd.y} />
    {/if}
    {#each active as dot, index (`active-${index}`)}
        <circle cx={dot.x} cy={dot.y} r="4" fill={dot.color} />
    {/each}
    {#if withTotals}
        {#each shape.rows as row (row.row)}
            <text
                class="fill-foreground text-xs font-medium"
                x={layout.categoryAt(row.row)}
                y={layout.valueAt(totalOf(row)) - 6}
                text-anchor="middle"
            >
                {format.value(totalOf(row))}
            </text>
        {/each}
    {/if}
</HoverLayer>
