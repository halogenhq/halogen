<script lang="ts">
    import { chartColor, colorClass, type Stat } from '@halogenhq/core';
    import { comparisonChange } from '@halogenhq/core/chart';
    import { replaceValues } from '@halogenhq/core/formatted-value';
    import { hasLine } from '@halogenhq/core/grid';
    import { progressBar } from '@halogenhq/core/progress';
    import Icon from '@/components/icon.svelte';
    import { ProgressBar } from '@/components/patterns/progress-bar';
    import Sparkline from '@/components/patterns/sparkline.svelte';
    import type { WidgetReload } from '@/components/widgets/widget-reload';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import RangePicker from './range-picker.svelte';
    import StatComparison from './stat-comparison.svelte';
    import { TREND_COLORS } from './trend-colors';
    import { useWritten } from './use-written';
    import WidgetLink from './widget-link.svelte';

    // Every figure has the same rows, whatever it shows, so that a row of them lines up: the label with the range picker at
    // its end, the value with its sparkline, the bar toward its target, then the comparison and the description. One that
    // links stretches its label's link over itself, under the picker, since a link holds no control.
    let {
        stat,
        figure,
        isLineUnder,
        reload,
    }: { stat: Stat; figure: Stat['value']; isLineUnder: boolean; reload?: WidgetReload } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const written = useWritten();

    const bar = $derived(
        stat.progress && progressBar(stat.value, stat.progress.maxValue, { ...stat.progress, color: stat.color }),
    );
    const max = $derived(bar && (written(stat, stat.progress?.maxValue) ?? String(bar.max)));
    const description = $derived(
        stat.description &&
            replaceValues(stat.description, stat.descriptionValues, {
                locale: locale.current,
                timeZone: timeZone.current,
            }),
    );
    const descriptionColor = $derived(stat.descriptionColor ?? stat.color);
    const change = $derived(stat.comparison ? comparisonChange(stat.comparison, { locale: locale.current }) : null);
    // A compared figure's line follows its comparison, so that it never rises in green over a fall.
    const lineColor = $derived(stat.chartColor ?? (change ? (TREND_COLORS[change.direction] ?? 'gray') : stat.color));
</script>

<div
    class={cn(
        'flex h-full flex-col gap-1.5 ps-4 pe-2 pt-3 pb-4 @md:pe-4',
        stat.url && 'relative has-[a:hover]:bg-muted/50',
    )}
    data-halogen-stat=""
>
    <div>
        <div class="flex min-h-7 items-center gap-2">
            <div class="flex min-w-0 flex-1 items-center gap-2 font-medium text-muted-foreground" role="term">
                {#if stat.icon}
                    <Icon class="size-4 shrink-0" name={stat.icon} aria-hidden="true" />
                {/if}
                {#if stat.url}
                    <WidgetLink
                        class="min-w-0 flex-1 outline-none after:absolute after:inset-0 focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset"
                        href={stat.url}
                    >
                        {stat.label}
                    </WidgetLink>
                {:else}
                    {stat.label}
                {/if}
            </div>
            {#if reload && stat.ranges && stat.range}
                <div class="relative z-1 ms-auto -me-0.75 shrink-0 @md:-me-2.75">
                    <RangePicker label={stat.label} range={stat.range} ranges={stat.ranges} {reload} />
                </div>
            {/if}
        </div>
        <!-- A sparkline beside its figure takes the room that the figure leaves. -->
        <div class={cn('mt-0.5 flex', isLineUnder ? 'flex-col' : 'items-end justify-between gap-4')} role="definition">
            <span
                class="text-2xl/7 font-semibold tracking-tight wrap-anywhere tabular-nums @max-xs:text-xl/7 @2xl:text-[1.75rem]/8"
            >
                {figure ?? '—'}{#if max}
                    {' '}<span
                        class="inline-block max-w-full text-sm font-normal tracking-normal text-muted-foreground"
                    >
                        {t('widgets.stats.target', { target: max })}
                    </span>
                {/if}
            </span>
            {#if stat.chart && hasLine(stat)}
                <Sparkline
                    class={cn('max-w-45 pe-2 @md:pe-0', isLineUnder ? 'w-full' : 'min-w-0 flex-1')}
                    points={stat.chart}
                    color={chartColor(lineColor, 0)}
                />
            {/if}
        </div>
    </div>
    {#if bar}
        <ProgressBar
            value={bar.value}
            max={bar.max}
            color={bar.color}
            label={stat.label}
            valueText={t('values.progress', { value: String(figure), max: String(max) })}
        />
    {/if}
    {#if change || description}
        <div class="flex flex-col gap-1 text-xs">
            {#if stat.comparison}
                <StatComparison comparison={stat.comparison} range={stat.range} />
            {/if}
            {#if description}
                <p
                    class={cn(
                        'flex items-center gap-1',
                        descriptionColor ? colorClass(descriptionColor, 'text') : 'text-muted-foreground',
                    )}
                >
                    {#if stat.descriptionIcon}
                        <Icon class="size-3.5 shrink-0" name={stat.descriptionIcon} aria-hidden="true" />
                    {/if}
                    {description}
                </p>
            {/if}
        </div>
    {/if}
</div>
