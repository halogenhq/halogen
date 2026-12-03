import { cn } from 'cn';
import { textColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { Card, CardContent } from '@/components/ui/card';
import { chartColor } from '@/components/widgets/chart-color';
import { formatNumber } from '@/lib/format';
import type { Stat, StatsOverview } from '@/types';

/** A stats overview's figures, side by side: each its label, value, description and sparkline. */
export function StatsOverviewWidget({ data }: { data: StatsOverview }) {
    return (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-[repeat(auto-fit,minmax(14rem,1fr))]">
            {data.stats.map((stat, index) => (
                <StatCard key={index} stat={stat} />
            ))}
        </div>
    );
}

function StatCard({ stat }: { stat: Stat }) {
    const value = typeof stat.value === 'number' ? formatNumber(stat.value, stat.numeric ?? {}) : stat.value;
    return (
        <Card size="sm">
            <CardContent className="flex flex-col gap-1">
                <dl className="flex flex-col gap-1">
                    <dt className="text-sm text-muted-foreground">{stat.label}</dt>
                    <dd className="text-2xl font-semibold tabular-nums">{value ?? '—'}</dd>
                </dl>
                {stat.description && (
                    <p
                        className={cn(
                            'flex items-center gap-1 text-sm',
                            stat.color ? textColor(stat.color) : 'text-muted-foreground',
                        )}
                    >
                        {stat.descriptionIcon && <Icon name={stat.descriptionIcon} aria-hidden className="size-4" />}
                        {stat.description}
                    </p>
                )}
                {stat.chart && stat.chart.length > 1 && (
                    <Sparkline points={stat.chart} color={chartColor(stat.color, 0)} />
                )}
            </CardContent>
        </Card>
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
