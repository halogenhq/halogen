import {
    breadcrumbItems,
    linkCacheTags,
    rememberedQuery,
    rememberQuery,
    translator,
    type DashboardProps,
    type FormValues,
    type SharedProps,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef } from 'react';
import { PanelLink } from '@/components/panel-link';
import { Item, ItemContent, ItemTitle } from '@/components/ui/item';
import { SubNavigation } from '@/components/sub-navigation';
import { Suspense } from '@/components/suspense';
import { DashboardFiltersLoading, DashboardFilterTriggerLoading } from '@/components/widgets/dashboard-filters-loading';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import type { PageLayout } from '@/types';

type Props = DashboardProps;

const PageHeaderActions = lazyExport(chunks.headerActions, 'PageHeaderActions');
const DashboardFilters = lazyExport(chunks.dashboardFilters, 'DashboardFilters');
const DashboardFilterTrigger = lazyExport(chunks.dashboardFilters, 'DashboardFilterTrigger');

// The panel's home page without a dashboard shows an item for each page of its navigation instead.
export default function Dashboard({ dashboard, filterErrors, subNavigation }: Props) {
    useRememberedFilters(dashboard, filterErrors);
    if (!dashboard) return <NavigationCards />;
    return (
        <SubNavigation items={subNavigation}>
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        </SubNavigation>
    );
}

// The panel's links to the dashboard carry the filters last applied, so only a redirect, or an address that the browser
// loads, arrives without them and returns to them (D22); applying none forgets them.
function useRememberedFilters(dashboard: DashboardProps['dashboard'], errors: DashboardProps['filterErrors']) {
    const { url, props } = usePage();
    const restored = useRef(false);
    const remember = useEffectEvent(() => {
        if (!dashboard) return;
        if (!dashboard.persistFilters) return rememberQuery('dashboard', props, dashboard.url, '');
        const current = filtersQuery(window.location.search);
        if (!restored.current) {
            restored.current = true;
            const stored = rememberedQuery('dashboard', props, dashboard.url);
            if (current === '' && stored) {
                router.visit(`${dashboard.url}?${stored}`, {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                });
                return;
            }
        }
        if (current === '' || Object.keys(errors ?? {}).length === 0)
            rememberQuery('dashboard', props, dashboard.url, current);
    });
    useEffect(() => remember(), [url]);
}

function filtersQuery(search: string) {
    const params = new URLSearchParams(search);
    return new URLSearchParams([...params].filter(([name]) => name.startsWith('filters['))).toString();
}

function NavigationCards() {
    const { panel } = usePage().props;
    return (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(min(16rem,100%),1fr))] gap-4">
            {(panel.navigation ?? [])
                .flatMap((group) => group.items)
                .map((item) => (
                    <Item
                        key={item.url}
                        variant="outline"
                        data-halogen-card=""
                        render={<PanelLink href={item.url} prefetch cacheTags={linkCacheTags(panel.path, item.url)} />}
                    >
                        <ItemContent>
                            <ItemTitle>{item.label}</ItemTitle>
                        </ItemContent>
                    </Item>
                ))}
        </div>
    );
}

Dashboard.layout = (props: Props & SharedProps): PageLayout => {
    const { dashboard } = props;
    const filters = dashboard?.filters && {
        dashboard,
        values: (props.filters ?? {}) as FormValues,
        errors: props.filterErrors ?? {},
        optionLabels: props.optionLabels ?? undefined,
    };
    const trigger = filters && dashboard.filtersInModal && (
        <Suspense key={dashboard.url} fallback={<DashboardFilterTriggerLoading values={filters.values} />}>
            <DashboardFilterTrigger {...filters} />
        </Suspense>
    );
    // The Filters button joins the toolbar as the page's own control, so that the toolbar is the header's and measures
    // the room the header gives it.
    const actions = dashboard?.headerActions?.length ? (
        <Suspense>
            <PageHeaderActions
                actions={dashboard.headerActions}
                states={props.actionStates ?? {}}
                controls={trigger || undefined}
            />
        </Suspense>
    ) : (
        trigger || undefined
    );
    return [
        AppLayout,
        {
            title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
            breadcrumbs: breadcrumbItems(props.breadcrumbs),
            actions,
            headerFilters: filters && !dashboard.filtersInModal && (
                <Suspense
                    key={dashboard.url}
                    fallback={<DashboardFiltersLoading filters={dashboard.filters!} values={filters.values} />}
                >
                    <DashboardFilters {...filters} />
                </Suspense>
            ),
        },
    ];
};
