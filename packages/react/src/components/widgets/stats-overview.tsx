import {
    chartColor,
    colorClass,
    formatNumber,
    isPanelUrl,
    type Stat,
    type StatComparison,
    type StatRange,
    type StatsOverview,
    type WidgetEmptyState,
} from '@halogenhq/core';
import { comparisonChange, comparisonMessage, statRangeMessage } from '@halogenhq/core/chart';
import { formatValue, replaceValues } from '@halogenhq/core/formatted-value';
import { gridItem, hasLine, statPlaces } from '@halogenhq/core/grid';
import { progressBar } from '@halogenhq/core/progress';
import { Link } from '@inertiajs/react';
import { ChartNoAxesColumnIcon, TrendingDownIcon, TrendingUpIcon } from 'lucide-react';
import type { ComponentProps, CSSProperties } from 'react';
import { GridLayout } from '@/components/fields/grid';
import { Icon } from '@/components/icon';
import { EmptyState } from '@/components/patterns/empty-state';
import { Skeleton } from '@/components/ui/skeleton';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { Sparkline } from '@/components/patterns/sparkline';
import { Button } from '@/components/patterns/button';
import { Suspense } from '@/components/suspense';
import { StatsCard } from '@/components/widgets/widget-frame';
import type { WidgetReload } from '@/components/widgets/widget-select';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

const WidgetSelect = lazyExport(chunks.widgetSelect, 'WidgetSelect');

type OverviewProps = Omit<ComponentProps<typeof StatsCard>, 'children'> & {
    data: StatsOverview;
    name?: string;
    prop?: string;
};

// One card, whose rules part its figures. An overview without figures shows its empty state, or nothing. A stat's range
// travels under the widget's name, as `audience-overview[range]=7d`, so a screen's overview, which reloads nothing,
// offers no picker.
export function StatsOverviewWidget({ data, name, prop, ...header }: OverviewProps) {
    if (data.stats.length === 0) {
        return data.emptyState ? (
            <StatsCard {...header}>
                <div className="py-4">
                    <WidgetEmptyStateView state={data.emptyState} />
                </div>
            </StatsCard>
        ) : null;
    }
    const reload = name && prop ? { name, prop } : undefined;
    return (
        <StatsCard {...header}>
            <Stats stats={data.stats} reload={reload} isHeaded={!!header.heading} />
        </StatsCard>
    );
}

// More characters than half a phone holds of a figure.
const LONG = 11;

function Stats({ stats, reload, isHeaded }: { stats: Stat[]; reload?: WidgetReload; isHeaded: boolean }) {
    const written = useWritten();
    const figures = stats.map((stat) => written(stat, stat.value) ?? stat.value);
    const { columns, spans, isLineUnder } = statPlaces(
        stats.map((stat, index) => ({
            isWide: (!!reload && !!stat.ranges && !!stat.range) || hasLine(stat),
            hasLine: hasLine(stat),
            isLong: String(figures[index] ?? '').length > LONG,
        })),
    );
    return (
        // Each figure draws the rules before and over it, which the card cuts at its own edges.
        <GridLayout columns={columns} className={cn('-ms-px gap-0', !isHeaded && '-mt-px')}>
            {stats.map((stat, index) => {
                const span = gridItem(columns, { columnSpan: spans[index] }, 1);
                return (
                    <div
                        key={index}
                        className={cn('min-w-0 border-s border-t', span.className)}
                        style={span.style as CSSProperties}
                    >
                        <StatCell stat={stat} figure={figures[index]} isLineUnder={isLineUnder} reload={reload} />
                    </div>
                );
            })}
        </GridLayout>
    );
}

// A moment, a size or a length of time writes as its format says. A number formats, and so does the text of an exact
// decimal under a number format, as a sum of a decimal column arrives, so that JS never rounds it; any other text, such
// as "21%", has no format.
function useWritten() {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return (stat: Stat, number: unknown) =>
        stat.valueFormat
            ? formatValue(number, stat.valueFormat, { locale, timeZone })
            : typeof number === 'number' || stat.numeric
              ? formatNumber(number, { locale, ...stat.numeric })
              : null;
}

// Every figure has the same rows, whatever it shows, so that a row of them lines up: the label with the range picker at
// its end, the value with its sparkline, the bar toward its target, then the comparison and the description. One that
// links stretches its label's link over itself, under the picker, since a link holds no control.
function StatCell({
    stat,
    figure,
    isLineUnder,
    reload,
}: {
    stat: Stat;
    figure: Stat['value'];
    isLineUnder: boolean;
    reload?: WidgetReload;
}) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const written = useWritten();
    const bar =
        stat.progress && progressBar(stat.value, stat.progress.maxValue, { ...stat.progress, color: stat.color });
    const max = bar && (written(stat, stat.progress?.maxValue) ?? String(bar.max));
    const description =
        stat.description && replaceValues(stat.description, stat.descriptionValues, { locale, timeZone });
    const descriptionColor = stat.descriptionColor ?? stat.color;
    // A compared figure's line follows its comparison, so that it never rises in green over a fall.
    const change = stat.comparison ? comparisonChange(stat.comparison, { locale }) : null;
    const lineColor = stat.chartColor ?? (change ? (TREND_COLORS[change.direction] ?? 'gray') : stat.color);
    const picker = reload && stat.ranges && stat.range && (
        <Suspense fallback={<Skeleton className="h-7 w-28" />}>
            <WidgetSelect
                quiet
                label={t('widgets.stats.range', { label: stat.label })}
                reload={reload}
                queryKey="range"
                value={stat.range}
                items={stat.ranges.map((range) => {
                    const message = statRangeMessage(range);
                    return { value: range, label: message ? t(message.key, message.replacements) : range };
                })}
            />
        </Suspense>
    );
    return (
        <div
            data-halogen-stat=""
            className={cn(
                'flex h-full flex-col gap-1.5 ps-4 pe-2 pt-3 pb-4 @md:pe-4',
                stat.url && 'relative has-[a:hover]:bg-muted/50',
            )}
        >
            <div>
                <div className="flex min-h-7 items-center gap-2">
                    {/* Safari breaks a label that is as wide as its own words. */}
                    <div
                        role="term"
                        className="flex min-w-0 flex-1 items-center gap-2 font-medium text-muted-foreground"
                    >
                        {stat.icon && <Icon name={stat.icon} aria-hidden className="size-4 shrink-0" />}
                        {stat.url ? (
                            <WidgetLink
                                href={stat.url}
                                className="min-w-0 flex-1 outline-none after:absolute after:inset-0 focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset"
                            >
                                {stat.label}
                            </WidgetLink>
                        ) : (
                            stat.label
                        )}
                    </div>
                    {picker && <div className="relative z-1 ms-auto -me-0.75 shrink-0 @md:-me-2.75">{picker}</div>}
                </div>
                {/* A sparkline beside its figure takes the room that the figure leaves. */}
                <div
                    role="definition"
                    className={cn('mt-0.5 flex', isLineUnder ? 'flex-col' : 'items-end justify-between gap-4')}
                >
                    <span className="text-2xl/7 font-semibold tracking-tight wrap-anywhere tabular-nums @max-xs:text-xl/7 @2xl:text-[1.75rem]/8">
                        {figure ?? '—'}
                        {max && (
                            <>
                                {' '}
                                <span className="inline-block max-w-full text-sm font-normal tracking-normal text-muted-foreground">
                                    {t('widgets.stats.target', { target: max })}
                                </span>
                            </>
                        )}
                    </span>
                    {stat.chart && hasLine(stat) && (
                        <Sparkline
                            points={stat.chart}
                            color={chartColor(lineColor, 0)}
                            className={cn('max-w-45 pe-2 @md:pe-0', isLineUnder ? 'w-full' : 'min-w-0 flex-1')}
                        />
                    )}
                </div>
            </div>
            {bar && (
                <ProgressBar
                    value={bar.value}
                    max={bar.max}
                    color={bar.color}
                    label={stat.label}
                    valueText={t('values.progress', { value: String(figure), max: String(max) })}
                />
            )}
            {(change || description) && (
                <div className="flex flex-col gap-1 text-xs">
                    {stat.comparison && <Comparison comparison={stat.comparison} range={stat.range} />}
                    {description && (
                        <p
                            className={cn(
                                'flex items-center gap-1',
                                descriptionColor ? colorClass(descriptionColor, 'text') : 'text-muted-foreground',
                            )}
                        >
                            {stat.descriptionIcon && (
                                <Icon name={stat.descriptionIcon} aria-hidden className="size-3.5 shrink-0" />
                            )}
                            {description}
                        </p>
                    )}
                </div>
            )}
        </div>
    );
}

const TREND_COLORS = { up: 'success', down: 'danger', flat: null } as const;

function Comparison({ comparison, range }: { comparison: StatComparison; range?: StatRange }) {
    const t = useTranslator();
    const change = comparisonChange(comparison, { locale: useFormattingLocale() });
    if (!change) return null;
    const message = comparisonMessage(comparison, range);
    const icon = { up: TrendingUpIcon, down: TrendingDownIcon, flat: null } as const;
    const tone = TREND_COLORS[change.direction];
    const TrendIcon = icon[change.direction];
    return (
        <p className={cn('flex items-center gap-1', tone ? colorClass(tone, 'text') : 'text-muted-foreground')}>
            {TrendIcon && <TrendIcon aria-hidden className="size-3.5 shrink-0" />}
            {t(message.key, { ...message.replacements, change: change.text })}
        </p>
    );
}

// The host may name any address, and a visit can't leave the panel.
function WidgetLink({ href, ...props }: Pick<ComponentProps<'a'>, 'className' | 'children'> & { href: string }) {
    return isPanelUrl(href, usePanel().path) ? <Link {...props} href={href} /> : <a {...props} href={href} />;
}

export function WidgetEmptyStateView({ state }: { state: WidgetEmptyState }) {
    return (
        <EmptyState
            icon={state.icon ? <Icon name={state.icon} /> : <ChartNoAxesColumnIcon />}
            title={state.heading}
            // The widget's own heading is the region's.
            titleAs="p"
            description={state.description}
            actions={
                state.action && (
                    <Button variant="outline" render={<WidgetLink href={state.action.url} />}>
                        {state.action.label}
                    </Button>
                )
            }
        />
    );
}
