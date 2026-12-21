import { cn } from '@/lib/cn';

// A line without axes, whose lowest value lies at the bottom. One value draws a level line.
export function Sparkline({
    points,
    color,
    label,
    className,
}: {
    points: number[];
    color: string;
    // Without one, the figure beside the line says what it shows.
    label?: string;
    className?: string;
}) {
    const drawn = points.length === 1 ? [points[0], points[0]] : points;
    const [min, max] = [Math.min(...drawn), Math.max(...drawn)];
    const range = max - min || 1;
    const step = 100 / (drawn.length - 1);
    const path = drawn.map((point, index) => `${index * step},${30 - ((point - min) / range) * 28 - 1}`).join(' ');
    return (
        <svg
            viewBox="0 0 100 30"
            preserveAspectRatio="none"
            role={label ? 'img' : undefined}
            aria-label={label}
            aria-hidden={label ? undefined : true}
            className={cn('h-8', className)}
        >
            <polyline points={path} fill="none" stroke={color} strokeWidth={2} vectorEffect="non-scaling-stroke" />
        </svg>
    );
}
