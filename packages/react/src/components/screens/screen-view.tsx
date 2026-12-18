import { trim, type ScreenPartData, type ScreenPartView, type ScreenView as View, type Widget } from '@halogenhq/core';
import { renderAnswer } from '@halogenhq/core/markdown';
import { screenPartData } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { InfoIcon } from 'lucide-react';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { HostComponent } from '@/components/host-component';
import { BrowserSuspense, Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

const ChartWidget = lazyExport(chunks.chart, 'ChartWidget');
const ScreenTable = lazyExport(chunks.screenTable, 'ScreenTable');
const RecordView = lazyExport(() => import('@/components/record-view'), 'RecordView');

// From the container's `2xl` up, a half takes three of six tracks, and a third two from `4xl`, so that a screen in the
// side panel stacks its parts and the same screen on a page sets them side by side.
const WIDTHS = {
    full: 'col-span-full',
    half: 'col-span-full @2xl:col-span-3',
    third: 'col-span-full @2xl:col-span-3 @4xl:col-span-2',
};

// On its own page, under the page's title, or in an answer, under the screen's title in a message.
type Place = 'page' | 'answer';

// A screen's parts in the order that it gives them, each with the data that its own URL answers. A part that names
// something gone or closed to the viewer comes as a notice, in its place.
export function ScreenView({ view, place }: { view: View; place: Place }) {
    return (
        <div className="@container">
            <div className="grid grid-cols-1 gap-sections @2xl:grid-cols-6">
                {view.parts.map((part, index) => (
                    <div key={index} className={cn('min-w-0', WIDTHS[part.width ?? 'full'])}>
                        <Part part={part} index={index} place={place} />
                    </div>
                ))}
            </div>
        </div>
    );
}

type PartProps = { part: ScreenPartView; index: number; place: Place };

function Part({ part, index, place }: PartProps) {
    switch (part.type) {
        case 'text':
            return <Text text={part.text ?? ''} />;
        case 'notice':
            return (
                <p className="flex items-start gap-2 rounded-lg border border-dashed p-4 text-sm text-muted-foreground">
                    <InfoIcon aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
                    {part.text}
                </p>
            );
        default:
            return <DataPart part={part} index={index} place={place} />;
    }
}

// The model writes Markdown, which core draws without images, HTML or links out of the panel.
function Text({ text }: { text: string }) {
    const { path } = usePanel();
    const html = useMemo(() => renderAnswer(text, path), [text, path]);
    return <div className="rich-content" dangerouslySetInnerHTML={{ __html: html }} />;
}

// A part's data loads once it shows, and again when the screen comes anew, as a refresh brings it. A table's page, sort,
// search and filters go with the request, and it shows what it has while the next one loads.
function usePartData(part: ScreenPartView, params: ListParams | undefined) {
    const [state, setState] = useState<{ data?: ScreenPartData; loading: boolean; failed: boolean }>({
        loading: true,
        failed: false,
    });
    const [reads, setReads] = useState(0);
    const query = JSON.stringify(params ?? {});
    useEffect(() => {
        if (!part.dataUrl) return;
        setState((current) => ({ ...current, loading: true, failed: false }));
        const controller = new AbortController();
        screenPartData(part.dataUrl, JSON.parse(query) as Record<string, unknown>, controller.signal).then(
            (data) => setState({ data, loading: false, failed: false }),
            () => {
                if (!controller.signal.aborted) setState((current) => ({ ...current, loading: false, failed: true }));
            },
        );
        return () => controller.abort();
    }, [part, query, reads]);
    return { ...state, retry: () => setReads((count) => count + 1) };
}

function DataPart({ part, index, place }: PartProps) {
    const t = useTranslator();
    const Heading = place === 'page' ? 'h2' : 'h5';
    const [params, setParams] = useState<ListParams>();
    const { data, loading, failed, retry } = usePartData(part, params);
    const label = trim(t('widgets.loading', { heading: part.heading ?? '' }));
    const placeholder = (
        <div role="status" aria-label={label} className="flex flex-col gap-2">
            <Skeleton className="h-6 w-1/3" />
            <Skeleton className={part.type === 'stats' ? 'h-20' : 'h-48'} />
        </div>
    );
    let body: ReactNode = placeholder;
    if (failed && !data) {
        body = (
            <div role="alert" className="flex flex-col items-start gap-2 text-sm text-muted-foreground">
                {t('widgets.failed')}
                <Button variant="outline" size="sm" className={cn('h-control-sm', controlSurface)} onClick={retry}>
                    {t('widgets.retry')}
                </Button>
            </div>
        );
    } else if (data) {
        body = (
            <Data
                part={part}
                data={data}
                index={index}
                loading={loading}
                visit={setParams}
                fallback={placeholder}
                place={place}
            />
        );
    }
    // A table is framed as a table, under its own heading, and figures are a row of cards of their own.
    if (part.type === 'table') return <section aria-label={part.heading}>{body}</section>;
    if (part.type === 'stats') {
        return (
            <section aria-label={part.heading} className="flex flex-col gap-3">
                {part.heading && <Heading className="text-section-title">{part.heading}</Heading>}
                {body}
            </section>
        );
    }
    return (
        <section aria-label={part.heading} className="h-full">
            <Card data-halogen-card="" className="h-full">
                {part.heading && (
                    <CardHeader>
                        <CardTitle>
                            <Heading>{part.heading}</Heading>
                        </CardTitle>
                    </CardHeader>
                )}
                <CardContent>{body}</CardContent>
            </Card>
        </section>
    );
}

function Data({
    part,
    data,
    index,
    loading,
    visit,
    fallback,
    place,
}: {
    part: ScreenPartView;
    data: ScreenPartData;
    index: number;
    loading: boolean;
    visit: (params: ListParams) => void;
    fallback: ReactNode;
    place: Place;
}) {
    switch (data.type) {
        case 'stats':
            return <StatsOverviewWidget data={data.stats} />;
        case 'chart':
            return (
                <BrowserSuspense fallback={fallback}>
                    <ChartWidget data={data.chart} name={`part-${index}`} prop="" heading={part.heading} colorsGroups />
                </BrowserSuspense>
            );
        case 'table':
            return (
                <Suspense fallback={fallback}>
                    <ScreenTable
                        data={data.table}
                        heading={part.heading}
                        listUrl={part.listUrl}
                        namespace={`part-${index}`}
                        source={{ visit, loading }}
                        inAnswer={place === 'answer'}
                    />
                </Suspense>
            );
        case 'record':
            return (
                <Suspense fallback={fallback}>
                    <RecordView {...data.record} fillsPage={false} />
                </Suspense>
            );
        case 'widget': {
            const widget: Widget = { name: `part-${index}`, component: part.component ?? '', heading: part.heading };
            return <HostComponent name={widget.component} props={{ widget, data: data.data }} fallback={fallback} />;
        }
    }
}
