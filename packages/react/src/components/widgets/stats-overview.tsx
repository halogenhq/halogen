import {
    chartColor,
    colorClass,
    formatNumber,
    type Stat,
    type StatComparison,
    type StatRange,
    type StatsOverview,
    type WidgetEmptyState,
} from '@halogenhq/core';
import { comparisonChange, comparisonMessage, statRangeMessage } from '@halogenhq/core/chart';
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
import { Suspense } from '@/components/suspense';
import type { WidgetReload } from '@/components/widgets/widget-select';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const WidgetSelect = lazyExport(chunks.widgetSelect, 'WidgetSelect');

// An overview without figures shows its empty state, or nothing. A stat's range travels under the widget's name, as
// `audience-overview[range]=7d`, so a screen's overview, which reloads nothing, offers no picker.
export function StatsOverviewWidget({ data, name, prop }: { data: StatsOverview; name?: string; prop?: string }) {
    if (data.stats.length === 0) {
        return data.emptyState ? <WidgetEmptyStateView state={data.emptyState} framed /> : null;
    }
    const reload = name && prop ? { name, prop } : undefined;
    return (
        <div className="tile-grid">
            {data.stats.map((stat, index) => (
                <StatCard key={index} stat={stat} reload={reload} />
            ))}
        </div>
    );
}

// Every tile has the same rows, whatever it shows: the label, with the range picker at its end, the value with its
// sparkline at the row's end, the bar toward its target, then the comparison and the description, so that a row of
// tiles lines up. A tile that links and picks a range stretches its label's link over itself, under the picker, since
// a link holds no control.
function StatCard({ stat, reload }: { stat: Stat; reload?: WidgetReload }) {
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
    const picker = reload && stat.ranges && stat.range && (
        <Suspense fallback={<span className="-my-1 ms-auto h-7 w-28" />}>
            <WidgetSelect
                label={t('widgets.stats.range', { label: stat.label })}
                reload={reload}
                queryKey="range"
                value={stat.range}
                items={stat.ranges.map((range) => {
                    const message = statRangeMessage(range);
                    return { value: range, label: message ? t(message.key, message.replacements) : range };
                })}
                className="relative z-raised -my-1 ms-auto text-foreground"
            />
        </Suspense>
    );
    const content = (
        <CardContent className="flex flex-col gap-1">
            <dl className="flex flex-col gap-1">
                <dt className="flex items-center gap-1.5 text-sm text-muted-foreground">
                    {stat.icon && <Icon name={stat.icon} aria-hidden className="size-4" />}
                    {stat.url && picker ? (
                        <Link href={stat.url} className="outline-none after:absolute after:inset-0">
                            {stat.label}
                        </Link>
                    ) : (
                        stat.label
                    )}
                    {picker}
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
                {stat.comparison && <Comparison comparison={stat.comparison} range={stat.range} />}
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
    if (!stat.url || picker)
        return (
            <Card
                size="sm"
                data-halogen-card=""
                data-halogen-stat=""
                className={cn(
                    stat.url &&
                        'relative transition-colors has-[a:hover]:bg-muted/50 has-[a:focus-visible]:outline-2 has-[a:focus-visible]:outline-offset-2 has-[a:focus-visible]:outline-ring',
                )}
            >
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

function Comparison({ comparison, range }: { comparison: StatComparison; range?: StatRange }) {
    const t = useTranslator();
    const change = comparisonChange(comparison, { locale: useFormattingLocale() });
    if (!change) return null;
    const message = comparisonMessage(comparison, range);
    const icon = { up: TrendingUpIcon, down: TrendingDownIcon, flat: null } as const;
    const tone = TREND_COLORS[change.direction];
    const TrendIcon = icon[change.direction];
    return (
        <dd
            className={cn('flex items-center gap-1 text-sm', tone ? colorClass(tone, 'text') : 'text-muted-foreground')}
        >
            {TrendIcon && <TrendIcon aria-hidden className="size-4" />}
            {t(message.key, { ...message.replacements, change: change.text })}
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
