import {
    chartColor,
    colorClass,
    formatNumber,
    type Stat,
    type StatComparison,
    type StatsOverview,
    type WidgetEmptyState,
} from '@halogenhq/core';
import { comparisonChange } from '@halogenhq/core/chart';
import { formatValue, replaceValues } from '@halogenhq/core/formatted-value';
import { progressBar } from '@halogenhq/core/progress';
import { Link } from '@inertiajs/react';
import { ChartNoAxesColumnIcon, TrendingDownIcon, TrendingUpIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { Icon } from '@/components/icon';
import { EmptyState } from '@/components/patterns/empty-state';
import { ProgressBar } from '@/components/patterns/progress-bar';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// An overview without figures shows its empty state, or nothing.
export function StatsOverviewWidget({ data }: { data: StatsOverview }) {
    if (data.stats.length === 0) {
        return data.emptyState ? <WidgetEmptyStateView state={data.emptyState} framed /> : null;
    }
    return (
        <div className="tile-grid">
            {data.stats.map((stat, index) => (
                <StatCard key={index} stat={stat} />
            ))}
        </div>
    );
}

// Every tile has the same rows, whatever it shows: the label, the value with its sparkline at the row's end, the bar
// toward its target, then the comparison and the description, so that a row of tiles lines up.
function StatCard({ stat }: { stat: Stat }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    // A moment, a size or a length of time writes as its format says. A number formats, and so does the text of an
    // exact decimal under a number format, as a sum of a decimal column arrives, so that JS never rounds it; any other
    // text, such as "21%", shows as it is.
    const written = (number: unknown) =>
        stat.valueFormat
            ? formatValue(number, stat.valueFormat, { locale, timeZone })
            : typeof number === 'number' || stat.numeric
              ? formatNumber(number, { locale, ...stat.numeric })
              : null;
    const formatted = written(stat.value);
    const value = formatted ?? stat.value;
    const bar =
        stat.progress && progressBar(stat.value, stat.progress.maxValue, { ...stat.progress, color: stat.color });
    const max = bar && (written(stat.progress?.maxValue) ?? String(bar.max));
    const description =
        stat.description && replaceValues(stat.description, stat.descriptionValues, { locale, timeZone });
    const descriptionColor = stat.descriptionColor ?? stat.color;
    // A compared figure's line follows its comparison, so that it never rises in green over a fall.
    const change = stat.comparison ? comparisonChange(stat.comparison, { locale }) : null;
    const lineColor = stat.chartColor ?? (change ? (TREND_COLORS[change.direction] ?? 'gray') : stat.color);
    const content = (
        <CardContent className="flex flex-col gap-1">
            <dl className="flex flex-col gap-1">
                <dt className="flex items-center gap-1.5 text-sm text-muted-foreground">
                    {stat.icon && <Icon name={stat.icon} aria-hidden className="size-4" />}
                    {stat.label}
                </dt>
                {/* The sparkline takes the room the figure leaves, and moves under a long figure in a narrow tile. */}
                <dd className="flex flex-wrap items-end justify-between gap-x-3">
                    <span className="text-stat tabular-nums">
                        {value ?? '—'}
                        {max && (
                            <span className="ps-1.5 text-sm font-normal tracking-normal text-muted-foreground">
                                {t('widgets.stats.target', { target: max })}
                            </span>
                        )}
                    </span>
                    {stat.chart && stat.chart.length > 1 && (
                        <Sparkline points={stat.chart} color={chartColor(lineColor, 0)} />
                    )}
                </dd>
                {bar && (
                    <dd className="py-1">
                        <ProgressBar
                            value={bar.value}
                            max={bar.max}
                            color={bar.color}
                            label={stat.label}
                            valueText={t('values.progress', { value: String(value), max: String(max) })}
                        />
                    </dd>
                )}
                {stat.comparison && <Comparison comparison={stat.comparison} />}
            </dl>
            {description && (
                <p
                    className={cn(
                        'flex items-center gap-1 text-sm',
                        descriptionColor ? colorClass(descriptionColor, 'text') : 'text-muted-foreground',
                    )}
                >
                    {stat.descriptionIcon && <Icon name={stat.descriptionIcon} aria-hidden className="size-4" />}
                    {description}
                </p>
            )}
        </CardContent>
    );
    if (!stat.url)
        return (
            <Card size="sm" data-halogen-card="" data-halogen-stat="">
                {content}
            </Card>
        );
    return (
        <Link
            href={stat.url}
            className="group/stat rounded-xl focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
            <Card
                size="sm"
                data-halogen-card=""
                data-halogen-stat=""
                className="h-full transition-colors group-hover/stat:bg-muted/50"
            >
                {content}
            </Card>
        </Link>
    );
}

const TREND_COLORS = { up: 'success', down: 'danger', flat: null } as const;

function Comparison({ comparison }: { comparison: StatComparison }) {
    const t = useTranslator();
    const change = comparisonChange(comparison, { locale: useFormattingLocale() });
    if (!change) return null;
    const icon = { up: TrendingUpIcon, down: TrendingDownIcon, flat: null } as const;
    const tone = TREND_COLORS[change.direction];
    const TrendIcon = icon[change.direction];
    return (
        <dd
            className={cn('flex items-center gap-1 text-sm', tone ? colorClass(tone, 'text') : 'text-muted-foreground')}
        >
            {TrendIcon && <TrendIcon aria-hidden className="size-4" />}
            {t('widgets.stats.compared', { change: change.text, count: comparison.days })}
        </dd>
    );
}

function Sparkline({ points, color }: { points: number[]; color: string }) {
    const [min, max] = [Math.min(...points), Math.max(...points)];
    const range = max - min || 1;
    const step = 100 / (points.length - 1);
    const path = points.map((point, index) => `${index * step},${30 - ((point - min) / range) * 28 - 1}`).join(' ');
    return (
        <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden className="mb-1 h-8 min-w-24 max-w-48 flex-1">
            <polyline points={path} fill="none" stroke={color} strokeWidth={2} vectorEffect="non-scaling-stroke" />
        </svg>
    );
}

// A stats overview's empty state stands in a card of its own, as its figures would; a chart's fills the chart's card.
export function WidgetEmptyStateView({ state, framed = false }: { state: WidgetEmptyState; framed?: boolean }) {
    const body = (
        <EmptyState
            icon={state.icon ? <Icon name={state.icon} /> : <ChartNoAxesColumnIcon />}
            title={state.heading}
            // The widget's own heading is the region's.
            titleAs="p"
            description={state.description}
            actions={
                state.action && (
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        render={<Link href={state.action.url} />}
                    >
                        {state.action.label}
                    </Button>
                )
            }
        />
    );
    return framed ? (
        <Card size="sm" data-halogen-card="">
            {body}
        </Card>
    ) : (
        body
    );
}
