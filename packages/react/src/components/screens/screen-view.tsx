import {
    recordTitle,
    trim,
    type ScreenPartData,
    type ScreenPartView,
    type ScreenView as View,
    type Widget,
} from '@halogenhq/core';
import { renderAnswer } from '@halogenhq/core/markdown';
import { screenPartData } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { InfoIcon } from 'lucide-react';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { HostComponent } from '@/components/host-component';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
import { Skeleton } from '@/components/ui/skeleton';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { StatsCard, StatsLoading, WidgetFrame } from '@/components/widgets/widget-frame';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

const ChartWidget = lazyExport(chunks.chart, 'ChartWidget');
const ChartTools = lazyExport(chunks.chart, 'ChartTools');
const ScreenTable = lazyExport(chunks.screenTable, 'ScreenTable');
const RecordView = lazyExport(() => import('@/components/record-view'), 'RecordView');

// From the container's `2xl` up, a half takes three of six tracks, and a third two from `4xl`.
const WIDTHS = {
    full: 'col-span-full',
    half: 'col-span-full @2xl:col-span-3',
    third: 'col-span-full @2xl:col-span-3 @4xl:col-span-2',
};

// On its own page, under the page's title, or in an answer, under the screen's title in a message.
type Place = 'page' | 'answer';

// A screen's parts in the order that it gives them, each with the data that its own URL answers. A part that names
// something gone or closed to the viewer comes as a notice, in its place. An answer stacks them on its card, and a table's
// rows are the card's own lines.
export function ScreenView({ view, place }: { view: View; place: Place }) {
    if (place === 'answer') {
        return view.parts.map((part, index) => (
            <div
                key={index}
                className={cn(
                    'min-w-0',
                    // A table's records start with a rule of their own.
                    (part.type !== 'table' || part.heading) && 'border-t',
                    part.type !== 'table' && 'px-4 py-3',
                )}
            >
                <Part part={part} index={index} place={place} />
            </div>
        ));
    }
    return (
        <div className="@container">
            <div className="grid grid-cols-1 gap-4 max-sm:gap-3 @2xl:grid-cols-6">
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
                // Part of the page from the start, so nothing announces it.
                <Alert role="note">
                    <InfoIcon aria-hidden="true" />
                    <AlertDescription>{part.text}</AlertDescription>
                </Alert>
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
    const [withData, setWithData] = useState(false);
    const { data, loading, failed, retry } = usePartData(part, params);
    const label = trim(t('widgets.loading', { heading: part.heading ?? '' }));
    const placeholder = (
        <div role="status" aria-label={label} className="flex flex-col gap-2">
            <Skeleton className="h-6 w-1/3" />
            <Skeleton className="h-48" />
        </div>
    );
    const framed = (content: ReactNode) => (
        <WidgetFrame heading={part.heading} headingAs={Heading}>
            {content}
        </WidgetFrame>
    );
    // A page's table draws its own card once it shows.
    const awaitsCard = part.type === 'table' && place === 'page';
    let body: ReactNode = placeholder;
    if (failed && !data) {
        body = (
            <Alert>
                <AlertDescription>{t('widgets.failed')}</AlertDescription>
                <AlertAction>
                    <Button variant="outline" size="xs" onClick={retry}>
                        {t('widgets.retry')}
                    </Button>
                </AlertAction>
            </Alert>
        );
    } else if (data) {
        body = (
            <Data
                part={part}
                data={data}
                index={index}
                loading={loading}
                visit={setParams}
                fallback={awaitsCard ? framed(placeholder) : placeholder}
                place={place}
                withData={withData}
            />
        );
    }
    // A table is framed as a table, under its own heading, and figures share a card, whose header has theirs.
    if (part.type === 'table') {
        return (
            <section aria-label={part.heading} className={cn(place === 'answer' && !data && 'px-4 py-3')}>
                {awaitsCard && !data ? framed(body) : body}
            </section>
        );
    }
    if (part.type === 'stats') {
        return (
            <section aria-label={part.heading}>
                {data ? (
                    body
                ) : failed ? (
                    <StatsCard heading={part.heading} headingAs={Heading}>
                        <div className="p-4">{body}</div>
                    </StatsCard>
                ) : (
                    <StatsLoading heading={part.heading} headingAs={Heading} />
                )}
            </section>
        );
    }
    // A record's title stands where the program gives the part no heading, and under the one that it gives.
    const title = data?.type === 'record' ? recordTitle(data.record.resource, data.record.record) : undefined;
    const heading = part.heading || title;
    return (
        <section aria-label={heading} className="h-full">
            <WidgetFrame
                heading={heading}
                description={title !== heading ? title : undefined}
                headingAs={Heading}
                tools={
                    data?.type === 'chart' && (
                        <Suspense fallback={null}>
                            <ChartTools
                                data={data.chart}
                                heading={part.heading}
                                withData={withData}
                                onWithData={setWithData}
                                colorsGroups
                            />
                        </Suspense>
                    )
                }
            >
                {body}
            </WidgetFrame>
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
    withData,
}: {
    part: ScreenPartView;
    data: ScreenPartData;
    index: number;
    loading: boolean;
    visit: (params: ListParams) => void;
    fallback: ReactNode;
    place: Place;
    withData: boolean;
}) {
    switch (data.type) {
        case 'stats':
            return (
                <StatsOverviewWidget
                    data={data.stats}
                    heading={part.heading}
                    headingAs={place === 'page' ? 'h2' : 'h5'}
                />
            );
        case 'chart':
            return (
                <Suspense fallback={fallback}>
                    <ChartWidget data={data.chart} heading={part.heading} withData={withData} colorsGroups />
                </Suspense>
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
            return <HostComponent name={widget.component} props={{ widget, props: data.data }} fallback={fallback} />;
        }
    }
}
