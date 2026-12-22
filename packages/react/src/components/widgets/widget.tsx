import {
    trim,
    type Chart,
    type ContainerSize,
    type ResponsiveCount,
    type StatsOverview,
    type TableWidgetData,
    type Widget,
} from '@halogenhq/core';
import { fillingSpans, gridColumns, gridItem } from '@halogenhq/core/grid';
import { Deferred, router, usePage } from '@inertiajs/react';
import { memo, useId, useState, type CSSProperties, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Suspense } from '@/components/suspense';
import { GridLayout } from '@/components/fields/grid';
import { HostComponent } from '@/components/host-component';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { usePolling } from '@/hooks/use-polling';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const StatsOverviewWidget = lazyExport(chunks.statsOverview, 'StatsOverviewWidget');
const ChartWidget = lazyExport(chunks.chart, 'ChartWidget');
const TableWidget = lazyExport(chunks.tableWidget, 'TableWidget');

export function widgetProp(name: string) {
    return `widget:${name}`;
}

// A page's header or footer widgets carry no columns of their own: as many of two as keep 14rem each, as the
// dashboard's are unless it sets them.
const pageColumns: ResponsiveCount = { default: 1, md: 2 };

// Hides a widget in a grid narrower than the container size from which it shows.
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

// Each widget's data is a prop of the page that loads right after it, in a group of its own, or once the widget scrolls
// into view for a chart, unless the widget is eager. A widget that a narrow grid leaves out never scrolls into view
// there, so its chart's data doesn't load.
export const Widgets = memo(function Widgets({
    widgets,
    columns = pageColumns,
    collapsesOnPhone = false,
}: {
    widgets: Widget[];
    columns?: ResponsiveCount;
    // A list's header widgets wait behind a button on a phone, so that its records start on the first screen.
    collapsesOnPhone?: boolean;
}) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const phone = useIsBelow('sm');
    const [shown, setShown] = useState(false);
    const id = useId();
    if (widgets.length === 0) return null;
    const tracks = gridColumns(columns);
    // A widget that a row would hold alone takes the row, rather than leave half of it empty.
    const spans = fillingSpans(tracks, widgets, 1);
    // Widgets that draw nothing, as an overview without figures does, leave no gap where they stand.
    const grid = (
        <div className="not-has-[section:not(:empty)]:hidden">
            <GridLayout id={id} columns={tracks} className="gap-sections">
                {widgets.map((widget, index) => {
                    const span = gridItem(tracks, { ...widget, columnSpan: spans[index] }, 1);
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
        </div>
    );
    if (!collapsesOnPhone || !phone) return grid;
    const headings = widgets.flatMap((widget) => widget.heading ?? []);
    const named = { headings: new Intl.ListFormat(locale).format(headings) };
    return (
        <>
            <Button
                variant="outline"
                className={cn('h-control self-start', controlSurface)}
                aria-expanded={shown}
                aria-controls={shown ? id : undefined}
                onClick={() => setShown(!shown)}
            >
                {headings.length > 0
                    ? t(shown ? 'widgets.hide' : 'widgets.show', named)
                    : t(shown ? 'widgets.hide_unnamed' : 'widgets.show_unnamed')}
            </Button>
            {shown && grid}
        </>
    );
});

const showsTable = ({ component }: Widget) => component === 'TableWidget' || component === 'CalendarWidget';

function WidgetCard({ widget }: { widget: Widget }) {
    const prop = widgetProp(widget.name);
    // A stats overview is a row of cards of its own, without one around them, and a table is framed as a table,
    // whose own heading is the widget's.
    const framed = widget.component !== 'StatsOverviewWidget' && !showsTable(widget);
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
                {widget.heading && !showsTable(widget) && (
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

function Poll({ prop, interval }: { prop: string; interval: number }) {
    usePolling(interval, () => ({ only: [prop] }), true);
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

// Reads the page, which each answer brings anew, while the widget draws again with its own data alone.
function Content({ widget, prop }: { widget: Widget; prop: string }) {
    return <Body widget={widget} prop={prop} data={usePage().props[prop]} />;
}

const Body = memo(function Body({ widget, prop, data }: { widget: Widget; prop: string; data: unknown }): ReactNode {
    switch (widget.component) {
        case 'StatsOverviewWidget':
            return (
                <Suspense fallback={<Loading widget={widget} />}>
                    <StatsOverviewWidget data={data as StatsOverview} name={widget.name} prop={prop} />
                </Suspense>
            );
        case 'ChartWidget':
            return (
                <Suspense fallback={<Loading widget={widget} />}>
                    <ChartWidget data={data as Chart} name={widget.name} prop={prop} heading={widget.heading} />
                </Suspense>
            );
        case 'TableWidget':
        case 'CalendarWidget':
            return (
                <Suspense fallback={<Loading widget={widget} />}>
                    <TableWidget
                        data={data as TableWidgetData}
                        name={widget.name}
                        prop={prop}
                        heading={widget.heading}
                        description={widget.description}
                    />
                </Suspense>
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
});
