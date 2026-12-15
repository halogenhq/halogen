import {
    trim,
    isWriting,
    type Chart,
    type ContainerSize,
    type ResponsiveCount,
    type StatsOverview,
    type TableWidgetData,
    type Widget,
} from '@halogenhq/core';
import { gridColumns, gridItem } from '@halogenhq/core/grid';
import { Deferred, router, usePage, usePoll } from '@inertiajs/react';
import { type CSSProperties, lazy, type ReactNode, useEffect } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Suspense } from '@/components/suspense';
import { GridLayout } from '@/components/fields/grid';
import { HostComponent } from '@/components/host-component';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { WhenShown } from '@/components/when-shown';
import { TableWidget } from '@/components/widgets/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

// Loaded on first use, since Recharts brings its weight to its chunk.
const ChartWidget = lazy(() =>
    import('@/components/widgets/chart').then((module) => ({ default: module.ChartWidget })),
);

/** The page prop that holds the data of the widget named `name`. */
export function widgetProp(name: string) {
    return `widget:${name}`;
}

/**
 * The grid of a page's header or footer widgets, whose schema carries no columns of its own: as many of two columns as
 * keep 14rem each, as the dashboard's are unless it sets them.
 */
const pageColumns: ResponsiveCount = { default: 1, md: 2 };

/** What hides a widget in a grid narrower than the container size from which it shows. */
const HIDDEN_BELOW: Record<ContainerSize, string> = {
    xs: '@max-xs:hidden',
    sm: '@max-sm:hidden',
    md: '@max-md:hidden',
    lg: '@max-lg:hidden',
    xl: '@max-xl:hidden',
    '2xl': '@max-2xl:hidden',
    '3xl': '@max-3xl:hidden',
    '4xl': '@max-4xl:hidden',
    '5xl': '@max-5xl:hidden',
    '6xl': '@max-6xl:hidden',
    '7xl': '@max-7xl:hidden',
};

/**
 * The widgets of a page in a grid of `columns`, each spanning its `columnSpan`, and each once the grid is as wide as its
 * `visibleFrom` container size. Each widget's data is a prop of the page that loads right after it, in a group of its
 * own, or once the widget scrolls into view for a chart, unless the widget is eager: a skeleton holds its place until
 * then, and a widget that failed to load says so and offers to load it again, while the others show. A widget that a
 * narrow grid leaves out never scrolls into view there, so its chart's data doesn't load.
 */
export function Widgets({ widgets, columns = pageColumns }: { widgets: Widget[]; columns?: ResponsiveCount }) {
    if (widgets.length === 0) return null;
    const tracks = gridColumns(columns);
    return (
        <GridLayout columns={tracks} className="gap-sections">
            {widgets.map((widget) => {
                const span = gridItem(tracks, widget, 1);
                return (
                    <div
                        key={widget.name}
                        className={cn(
                            'min-w-0',
                            span.className,
                            widget.visibleFrom && HIDDEN_BELOW[widget.visibleFrom],
                        )}
                        style={span.style as CSSProperties}
                    >
                        <WidgetCard widget={widget} />
                    </div>
                );
            })}
        </GridLayout>
    );
}

function WidgetCard({ widget }: { widget: Widget }) {
    const prop = widgetProp(widget.name);
    // A stats overview is a row of cards of its own, without one around them, and a table is framed as a table,
    // whose own heading is the widget's.
    const framed = widget.component !== 'StatsOverviewWidget' && widget.component !== 'TableWidget';
    const content = (
        <Deferred data={prop} fallback={<Loading widget={widget} />} rescue={<Failed prop={prop} />}>
            <Content widget={widget} prop={prop} />
        </Deferred>
    );
    const body = (
        <>
            {widget.pollingInterval != null && <Poll prop={prop} interval={widget.pollingInterval} />}
            {widget.whenVisible ? (
                <WhenShown prop={prop} fallback={<Loading widget={widget} />}>
                    {content}
                </WhenShown>
            ) : (
                content
            )}
        </>
    );
    if (!framed) {
        return (
            <section
                aria-label={widget.heading ?? undefined}
                data-halogen-widget={widget.name}
                className="flex flex-col gap-3"
            >
                {widget.heading && widget.component !== 'TableWidget' && (
                    <div>
                        <h2 className="text-section-title">{widget.heading}</h2>
                        {widget.description && (
                            <p className="mt-0.5 text-sm text-muted-foreground">{widget.description}</p>
                        )}
                    </div>
                )}
                {body}
            </section>
        );
    }
    return (
        <section aria-label={widget.heading ?? undefined} data-halogen-widget={widget.name} className="h-full">
            <Card data-halogen-card="" className="h-full">
                {widget.heading && (
                    <CardHeader>
                        <CardTitle>
                            <h2>{widget.heading}</h2>
                        </CardTitle>
                        {widget.description && <CardDescription>{widget.description}</CardDescription>}
                    </CardHeader>
                )}
                <CardContent>{body}</CardContent>
            </Card>
        </section>
    );
}

/**
 * Reloads the widget's data every `interval` milliseconds, and nothing else of the page. It pauses while a save is in
 * flight, which would otherwise race it for the save's toast (see `isWriting`), and skips a tick that a save beat.
 */
function Poll({ prop, interval }: { prop: string; interval: number }) {
    const poll = usePoll(interval, { only: [prop], onBefore: () => !isWriting() }, { autoStart: false });
    const writing = useIsWriting();
    useEffect(() => {
        if (writing) poll.stop();
        else poll.start();
    }, [writing]);
    return null;
}

function Loading({ widget }: { widget: Widget }) {
    const t = useTranslator();
    const label = trim(t('widgets.loading', { heading: widget.heading ?? '' }));
    // A widget that sets its placeholder's height holds that much room, as tall as what it shows once loaded.
    if (widget.placeholderHeight != null) {
        return (
            <div role="status" aria-label={label}>
                <Skeleton style={{ blockSize: `${widget.placeholderHeight}px` }} />
            </div>
        );
    }
    // A chart's own height, its drawing over its disclosure, so that what follows the widget doesn't move as it shows.
    if (widget.component === 'ChartWidget') {
        return (
            <div role="status" aria-label={label} className="flex flex-col gap-3">
                <Skeleton className="h-64" />
                <Skeleton className="h-5 w-24" />
            </div>
        );
    }
    return (
        <div role="status" aria-label={label} className="flex flex-col gap-2">
            <Skeleton className="h-6 w-1/3" />
            <Skeleton className={widget.component === 'StatsOverviewWidget' ? 'h-20' : 'h-48'} />
        </div>
    );
}

function Failed({ prop }: { prop: string }) {
    const t = useTranslator();
    return (
        <div role="alert" className="flex flex-col items-start gap-2 text-sm text-muted-foreground">
            {t('widgets.failed')}
            <Button
                variant="outline"
                size="sm"
                className={cn('h-control-sm', controlSurface)}
                onClick={() => router.reload({ only: [prop] })}
            >
                {t('widgets.retry')}
            </Button>
        </div>
    );
}

function Content({ widget, prop }: { widget: Widget; prop: string }): ReactNode {
    const data = usePage().props[prop];
    switch (widget.component) {
        case 'StatsOverviewWidget':
            return <StatsOverviewWidget data={data as StatsOverview} />;
        case 'ChartWidget':
            return (
                <Suspense fallback={<Loading widget={widget} />}>
                    <ChartWidget data={data as Chart} name={widget.name} prop={prop} heading={widget.heading} />
                </Suspense>
            );
        case 'TableWidget':
            return (
                <TableWidget
                    data={data as TableWidgetData}
                    name={widget.name}
                    prop={prop}
                    heading={widget.heading}
                    description={widget.description}
                />
            );
        default:
            return (
                <HostComponent
                    name={widget.component}
                    props={{ widget, data }}
                    fallback={<Loading widget={widget} />}
                />
            );
    }
}
