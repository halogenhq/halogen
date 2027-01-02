import { BAND_FOLDS_BELOW, type Chart, type Widget, widgetError, widgetProp } from '@halogenhq/core';
import { Deferred, usePage } from '@inertiajs/react';
import { ChevronDownIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { Card } from '@/components/ui/card';
import { WhenShown } from '@/components/when-shown';
import { Failed, Loading, Poll, useFold } from '@/components/widgets/widget';
import { useIsBelow } from '@/hooks/use-breakpoint';
import type { Slot } from '@/hooks/use-slot';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const ChartWidget = lazyExport(chunks.chart, 'ChartWidget');
const ChartControls = lazyExport(chunks.chart, 'ChartControls');
const ChartKey = lazyExport(chunks.chart, 'ChartKey');

// A list's counts beside its chart, on one card. The list, which knows its tabs, draws the counts into `counts`. Folded,
// the chart leaves its title and the counts go back to the tabs, but on a phone, where they are the tabs.
export function ListBand({ widget, counts }: { widget: Widget; counts: Slot }) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const { shown, toggle } = useFold(BAND_FOLDS_BELOW);
    const [withData, setWithData] = useState(false);
    const id = useId();
    const title = useId();
    const prop = widgetProp(widget.name);
    const held = usePage().props[prop];
    const error = widgetError(held);
    const data = error === undefined ? (held as Chart | undefined) : undefined;
    const loading = <Loading widget={widget} chartSize="band" />;
    const chart = (
        <Deferred data={prop} fallback={loading} rescue={<Failed prop={prop} />}>
            {error === undefined ? (
                <Suspense fallback={loading}>
                    <ChartWidget data={data as Chart} heading={widget.heading} size="band" withData={withData} />
                </Suspense>
            ) : (
                <Failed prop={prop} error={error} />
            )}
        </Deferred>
    );
    const headings = widget.heading ?? '';
    return (
        <Card data-halogen-card="" className="@container/band gap-0 py-0">
            <div className="flex flex-col @5xl/band:flex-row">
                {(phone || shown) && (
                    <div
                        ref={counts.ref}
                        className="flex min-h-18.25 shrink-0 border-b sm:min-h-14.25 @5xl/band:w-66 @5xl/band:border-e @5xl/band:border-b-0"
                    />
                )}
                <section
                    aria-labelledby={widget.heading ? title : undefined}
                    data-halogen-widget={widget.name}
                    className="flex min-w-0 flex-1 flex-col gap-2 px-4 py-2 sm:py-3"
                >
                    {widget.pollingInterval != null && <Poll prop={prop} interval={widget.pollingInterval} />}
                    <div className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1">
                        {widget.heading && (
                            <h2 id={title} className="min-w-0 truncate text-sm font-medium">
                                {widget.heading}
                            </h2>
                        )}
                        {shown && data && (
                            <Suspense fallback={null}>
                                <ChartKey data={data} heading={widget.heading} />
                            </Suspense>
                        )}
                        <div className="ms-auto flex shrink-0 items-center gap-1">
                            {shown && data && (
                                <>
                                    <Suspense fallback={null}>
                                        <ChartControls
                                            data={{ ...data, collapsible: undefined }}
                                            name={widget.name}
                                            prop={prop}
                                            heading={widget.heading}
                                            open
                                            onOpenChange={toggle}
                                        />
                                    </Suspense>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        aria-expanded={withData}
                                        onClick={() => setWithData(!withData)}
                                    >
                                        {t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data')}
                                    </Button>
                                </>
                            )}
                            <Button
                                variant="ghost"
                                size="sm"
                                aria-expanded={shown}
                                aria-controls={shown ? id : undefined}
                                aria-label={
                                    headings
                                        ? t(shown ? 'widgets.hide' : 'widgets.show', { headings })
                                        : t(shown ? 'widgets.hide_unnamed' : 'widgets.show_unnamed')
                                }
                                onClick={toggle}
                                className="-me-2.5"
                            >
                                {t(shown ? 'widgets.fold' : 'widgets.unfold')}
                                <ChevronDownIcon
                                    aria-hidden
                                    data-icon="inline-end"
                                    className={shown ? 'rotate-180' : undefined}
                                />
                            </Button>
                        </div>
                    </div>
                    {shown && widget.description && (
                        <p className="text-sm text-muted-foreground">{widget.description}</p>
                    )}
                    {shown && (
                        <div id={id}>
                            {widget.whenVisible ? (
                                <WhenShown prop={prop} fallback={loading}>
                                    {chart}
                                </WhenShown>
                            ) : (
                                chart
                            )}
                        </div>
                    )}
                </section>
            </div>
        </Card>
    );
}
