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
import { Link } from '@inertiajs/react';
import { ChartNoAxesColumnIcon } from 'lucide-react';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/**
 * A stats overview's figures, side by side: each its icon, label, value, comparison, description and sparkline, and
 * a link to the records it counts. An overview without figures shows its empty state.
 */
export function StatsOverviewWidget({ data }: { data: StatsOverview }) {
    if (data.stats.length === 0 && data.emptyState) return <WidgetEmptyStateView state={data.emptyState} framed />;
    return (
        <div className="tile-grid">
            {data.stats.map((stat, index) => (
                <StatCard key={index} stat={stat} />
            ))}
        </div>
    );
}

function StatCard({ stat }: { stat: Stat }) {
    const locale = useFormattingLocale();
    // A number formats, and so does the text of an exact decimal under a number format, as a sum of a decimal column
    // arrives, so that JS never rounds it; any other text, such as "21%", shows as it is.
    const formatted =
        typeof stat.value === 'number' || stat.numeric ? formatNumber(stat.value, stat.numeric ?? {}, locale) : null;
    const value = formatted ?? stat.value;
    const descriptionColor = stat.descriptionColor ?? stat.color;
    const content = (
        <CardContent className="flex flex-col gap-1">
            <dl className="flex flex-col gap-1">
                <dt className="flex items-center gap-1.5 text-sm text-muted-foreground">
                    {stat.icon && <Icon name={stat.icon} aria-hidden className="size-4" />}
                    {stat.label}
                </dt>
                <dd className="text-stat tabular-nums">{value ?? '—'}</dd>
                {stat.comparison && <Comparison comparison={stat.comparison} />}
            </dl>
            {stat.description && (
                <p
                    className={cn(
                        'flex items-center gap-1 text-sm',
                        descriptionColor ? colorClass(descriptionColor, 'text') : 'text-muted-foreground',
                    )}
                >
                    {stat.descriptionIcon && <Icon name={stat.descriptionIcon} aria-hidden className="size-4" />}
                    {stat.description}
                </p>
            )}
            {stat.chart && stat.chart.length > 1 && (
                <Sparkline points={stat.chart} color={chartColor(stat.chartColor ?? stat.color, 0)} />
            )}
        </CardContent>
    );
    if (!stat.url)
        return (
            <Card size="sm" data-halogen-card="" data-halogen-stat="">
                {content}
            </Card>
        );
    // The whole card leads to the records it counts, and shows so on hover and focus.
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

/** How the stat compares with its previous period, as "+12% vs the previous 30 days", colored by which way it went. */
function Comparison({ comparison }: { comparison: StatComparison }) {
    const t = useTranslator();
    const change = comparisonChange(comparison, useFormattingLocale());
    if (!change) return null;
    const color = { up: 'success', down: 'danger', flat: null } as const;
    const icon = { up: 'trending-up', down: 'trending-down', flat: null } as const;
    const tone = color[change.direction];
    const name = icon[change.direction];
    return (
        <dd
            className={cn('flex items-center gap-1 text-sm', tone ? colorClass(tone, 'text') : 'text-muted-foreground')}
        >
            {name && <Icon name={name} aria-hidden className="size-4" />}
            {t('widgets.stats.compared', { change: change.text, count: comparison.days })}
        </dd>
    );
}

/** A line through `points`, scaled to fill its box, as a picture of the figure's trend beside the figure itself. */
function Sparkline({ points, color }: { points: number[]; color: string }) {
    const [min, max] = [Math.min(...points), Math.max(...points)];
    const range = max - min || 1;
    const step = 100 / (points.length - 1);
    const path = points.map((point, index) => `${index * step},${30 - ((point - min) / range) * 28 - 1}`).join(' ');
    return (
        <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden className="mt-1 h-8 w-full">
            <polyline points={path} fill="none" stroke={color} strokeWidth={2} vectorEffect="non-scaling-stroke" />
        </svg>
    );
}

/**
 * What a chart or a stats overview shows when it has nothing to show: its icon, heading and description, and a link
 * to the page where its data comes from. A stats overview's stands in a card of its own, as its figures would.
 */
export function WidgetEmptyStateView({ state, framed = false }: { state: WidgetEmptyState; framed?: boolean }) {
    const body = (
        <div data-halogen-empty-state="" className="flex flex-col items-center gap-2 px-4 py-8 text-center">
            <div className="mb-2 flex size-12 items-center justify-center rounded-full bg-muted text-muted-foreground">
                {state.icon ? (
                    <Icon name={state.icon} aria-hidden className="size-6" />
                ) : (
                    <ChartNoAxesColumnIcon aria-hidden className="size-6" />
                )}
            </div>
            <p className="font-medium">{state.heading}</p>
            {state.description && <p className="max-w-sm text-sm text-muted-foreground">{state.description}</p>}
            {state.action && (
                <Button variant="outline" className="mt-2" render={<Link href={state.action.url} />}>
                    {state.action.label}
                </Button>
            )}
        </div>
    );
    return framed ? (
        <Card size="sm" data-halogen-card="">
            {body}
        </Card>
    ) : (
        body
    );
}
