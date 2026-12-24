import {
    readJson,
    trim,
    writeJson,
    type Chart,
    type ContainerSize,
    type ResponsiveCount,
    type StatsOverview,
    type TableWidgetData,
    type Widget,
} from '@halogenhq/core';
import { fillingSpans, gridColumns, gridItem } from '@halogenhq/core/grid';
import { Deferred, router, usePage } from '@inertiajs/react';
import { ChevronDownIcon } from 'lucide-react';
import { memo, useId, useState, type CSSProperties, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { GridLayout } from '@/components/fields/grid';
import { HostComponent } from '@/components/host-component';
import { Button } from '@/components/patterns/button';
import { SectionBody, SectionCard } from '@/components/patterns/section';
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { CHART_HEIGHT, type ChartSize } from '@/components/widgets/chart-size';
import { StatsCard, WidgetFrame } from '@/components/widgets/widget-frame';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useBrowserState } from '@/hooks/use-hydrated';
import { usePolling } from '@/hooks/use-polling';
import { useRememberedKey } from '@/hooks/use-query-key';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const StatsOverviewWidget = lazyExport(chunks.statsOverview, 'StatsOverviewWidget');
const ChartWidget = lazyExport(chunks.chart, 'ChartWidget');
const ChartControls = lazyExport(chunks.chart, 'ChartControls');
const ChartTools = lazyExport(chunks.chart, 'ChartTools');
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
    aboveList = false,
}: {
    widgets: Widget[];
    columns?: ResponsiveCount;
    // A list's header widgets are lower and fold behind a button, so that its records start on the first screen.
    aboveList?: boolean;
}) {
    if (widgets.length === 0) return null;
    const tracks = gridColumns(columns);
    // A widget that a row would hold alone takes the row, rather than leave half of it empty.
    const spans = fillingSpans(tracks, widgets, 1);
    // Widgets that draw nothing, as an overview without figures does, leave no gap where they stand.
    const grid = (
        <div className="not-has-[section:not(:empty)]:hidden">
            <GridLayout columns={tracks} className="gap-4">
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
                            <WidgetCard widget={widget} chartSize={aboveList ? 'compact' : 'regular'} />
                        </div>
                    );
                })}
            </GridLayout>
        </div>
    );
    return aboveList ? <Folding widgets={widgets}>{grid}</Folding> : grid;
});

// Open as the user last left it in this browser. Until then, a phone starts folded.
export function useFold() {
    const phone = useIsBelow('sm');
    const remembered = useRememberedKey('header-widgets');
    const [chosen, setChosen] = useBrowserState<string | null>(
        () => null,
        () => (remembered ? readJson(remembered, 'text') : null),
    );
    const shown = chosen ? chosen === 'open' : !phone;
    const toggle = () => {
        const next = shown ? 'collapsed' : 'open';
        setChosen(next);
        if (remembered) writeJson(remembered, next, 'text');
    };
    return { shown, toggle };
}

function Folding({ widgets, children }: { widgets: Widget[]; children: ReactNode }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const { shown, toggle } = useFold();
    const id = useId();
    const headings = widgets.flatMap((widget) => widget.heading ?? []);
    const named = { headings: new Intl.ListFormat(locale).format(headings) };
    return (
        <div className="flex flex-col gap-2">
            <Button
                variant="ghost"
                className="-ms-2.5 max-w-full max-sm:-my-2 self-start text-muted-foreground"
                aria-expanded={shown}
                aria-controls={shown ? id : undefined}
                onClick={toggle}
            >
                <ChevronDownIcon aria-hidden className={shown ? 'rotate-180' : undefined} />
                <span className="truncate">
                    {headings.length > 0
                        ? t(shown ? 'widgets.hide' : 'widgets.show', named)
                        : t(shown ? 'widgets.hide_unnamed' : 'widgets.show_unnamed')}
                </span>
            </Button>
            {shown && <div id={id}>{children}</div>}
        </div>
    );
}

const showsTable = ({ component }: Widget) => component === 'TableWidget' || component === 'CalendarWidget';

function WidgetCard({ widget, chartSize }: { widget: Widget; chartSize: ChartSize }) {
    const [open, setOpen] = useState(true);
    const [withData, setWithData] = useState(false);
    const prop = widgetProp(widget.name);
    // A stats overview and a table draw their own card, with the widget's heading in it.
    const framed = widget.component !== 'StatsOverviewWidget' && !showsTable(widget);
    const content = (
        <Deferred
            data={prop}
            fallback={<Loading widget={widget} chartSize={chartSize} />}
            rescue={
                framed ? (
                    <Failed prop={prop} />
                ) : (
                    <SectionCard>
                        <SectionBody>
                            <Failed prop={prop} heading={widget.heading} />
                        </SectionBody>
                    </SectionCard>
                )
            }
        >
            <Content widget={widget} prop={prop} chartSize={chartSize} withData={withData} />
        </Deferred>
    );
    const body = (
        <>
            {widget.pollingInterval != null && <Poll prop={prop} interval={widget.pollingInterval} />}
            {widget.whenVisible ? (
                <WhenShown prop={prop} fallback={<Loading widget={widget} chartSize={chartSize} />}>
                    {content}
                </WhenShown>
            ) : (
                content
            )}
        </>
    );
    return (
        <section aria-label={widget.heading ?? undefined} data-halogen-widget={widget.name} className="h-full">
            {framed ? (
                <WidgetFrame
                    heading={widget.heading}
                    description={widget.description}
                    tools={
                        widget.component === 'ChartWidget' && (
                            <HeaderTools
                                widget={widget}
                                prop={prop}
                                open={open}
                                onOpenChange={setOpen}
                                withData={withData}
                                onWithData={setWithData}
                            />
                        )
                    }
                >
                    {open && body}
                </WidgetFrame>
            ) : (
                body
            )}
        </section>
    );
}

// The chart's legend and controls come with its data.
function HeaderTools({
    widget,
    prop,
    open,
    onOpenChange,
    withData,
    onWithData,
}: {
    widget: Widget;
    prop: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    withData: boolean;
    onWithData: (withData: boolean) => void;
}) {
    const data = usePage().props[prop] as Chart | undefined;
    if (!data) return null;
    return (
        <Suspense fallback={null}>
            <ChartTools
                data={data}
                heading={widget.heading}
                shown={open}
                withData={withData}
                onWithData={onWithData}
                controls={
                    <ChartControls
                        data={data}
                        name={widget.name}
                        prop={prop}
                        heading={widget.heading}
                        open={open}
                        onOpenChange={onOpenChange}
                    />
                }
            />
        </Suspense>
    );
}

export function Poll({ prop, interval }: { prop: string; interval: number }) {
    usePolling(interval, () => ({ only: [prop] }), true);
    return null;
}

export function Loading({ widget, chartSize = 'regular' }: { widget: Widget; chartSize?: ChartSize }) {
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
    // A chart's own height, so that what follows the widget doesn't move as it shows.
    if (widget.component === 'ChartWidget') {
        return (
            <div role="status" aria-label={label}>
                <Skeleton style={{ blockSize: `${CHART_HEIGHT[chartSize]}px` }} />
            </div>
        );
    }
    // A row of figures, or two on a phone, since only the data says how many there are.
    if (widget.component === 'StatsOverviewWidget') {
        return (
            <div role="status" aria-label={label} className="@container">
                <StatsCard heading={widget.heading} description={widget.description}>
                    <Skeleton className="m-4 h-21 rounded-md @max-2xl:h-34" />
                </StatsCard>
            </div>
        );
    }
    const lines = (
        <div role="status" aria-label={label} className="flex flex-col gap-2">
            {showsTable(widget) && widget.heading ? (
                <h2 className="text-base font-medium">{widget.heading}</h2>
            ) : (
                <Skeleton className="h-6 w-1/3" />
            )}
            <Skeleton className="h-48" />
        </div>
    );
    return showsTable(widget) ? (
        <SectionCard>
            <SectionBody>{lines}</SectionBody>
        </SectionCard>
    ) : (
        lines
    );
}

// A table's card has no heading but the table's own, which didn't come.
export function Failed({ prop, heading }: { prop: string; heading?: string | null }) {
    const t = useTranslator();
    return (
        <div className="flex flex-col gap-4">
            {heading && <h2 className="text-base font-medium">{heading}</h2>}
            <Alert>
                <AlertDescription>{t('widgets.failed')}</AlertDescription>
                <AlertAction>
                    <Button variant="outline" size="xs" onClick={() => router.reload({ only: [prop] })}>
                        {t('widgets.retry')}
                    </Button>
                </AlertAction>
            </Alert>
        </div>
    );
}

// Reads the page, which each answer brings anew, while the widget draws again with its own data alone.
function Content({
    widget,
    prop,
    ...shown
}: {
    widget: Widget;
    prop: string;
    chartSize: ChartSize;
    withData: boolean;
}) {
    return <Body widget={widget} prop={prop} data={usePage().props[prop]} {...shown} />;
}

const Body = memo(function Body({
    widget,
    prop,
    data,
    chartSize,
    withData,
}: {
    widget: Widget;
    prop: string;
    data: unknown;
    chartSize: ChartSize;
    withData: boolean;
}): ReactNode {
    switch (widget.component) {
        case 'StatsOverviewWidget':
            return (
                <Suspense fallback={<Loading widget={widget} />}>
                    <StatsOverviewWidget
                        data={data as StatsOverview}
                        name={widget.name}
                        prop={prop}
                        heading={widget.heading}
                        description={widget.description}
                    />
                </Suspense>
            );
        case 'ChartWidget':
            return (
                <Suspense fallback={<Loading widget={widget} chartSize={chartSize} />}>
                    <ChartWidget data={data as Chart} heading={widget.heading} size={chartSize} withData={withData} />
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
