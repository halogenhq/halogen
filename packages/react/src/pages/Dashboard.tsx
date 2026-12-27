import {
    breadcrumbItems,
    rememberedQuery,
    rememberQuery,
    translator,
    type DashboardProps,
    type FormValues,
    type SharedProps,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef } from 'react';
import { Home } from '@/components/home';
import { SubNavigation } from '@/components/sub-navigation';
import { Suspense } from '@/components/suspense';
import { CustomizeDashboard, NoWidgets, useEndCustomizing } from '@/components/widgets/customize-dashboard';
import { DashboardFilters, DashboardFilterTrigger } from '@/components/widgets/dashboard-filters';
import { Widgets } from '@/components/widgets/widget';
import { useIsCustomizing } from '@/hooks/use-customizing';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import type { PageLayout } from '@/types';

type Props = DashboardProps;

const PageHeaderActions = lazyExport(chunks.headerActions, 'PageHeaderActions');
const CustomizedWidgets = lazyExport(chunks.dashboardLayout, 'CustomizedWidgets');

export default function Dashboard({ dashboard, filterErrors, guide, hiddenResources, subNavigation }: Props) {
    useRememberedFilters(dashboard, filterErrors);
    useEndCustomizing(dashboard?.url);
    const customizing = useIsCustomizing(dashboard?.url ?? '');
    if (!dashboard) return <Home guide={guide} hiddenResources={hiddenResources} />;
    const widgets =
        dashboard.widgets.length === 0 && dashboard.layout?.hidden.length ? (
            <NoWidgets />
        ) : (
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        );
    return (
        <SubNavigation items={subNavigation}>
            {customizing && dashboard.layout ? (
                <Suspense fallback={widgets}>
                    <CustomizedWidgets dashboard={dashboard} />
                </Suspense>
            ) : (
                widgets
            )}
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

Dashboard.layout = (props: Props & SharedProps): PageLayout => {
    const { dashboard } = props;
    const filters = dashboard?.filters && {
        dashboard,
        values: (props.filters ?? {}) as FormValues,
        errors: props.filterErrors ?? {},
        optionLabels: props.optionLabels ?? undefined,
    };
    const trigger = filters && dashboard.filtersInModal && <DashboardFilterTrigger key={dashboard.url} {...filters} />;
    const isEmpty = !dashboard?.widgets.length && !dashboard?.layout?.hidden.length;
    const customize = dashboard?.layout && !isEmpty && <CustomizeDashboard key={dashboard.url} dashboard={dashboard} />;
    const headerActions = dashboard?.headerActions?.length ? dashboard.headerActions : undefined;
    // They join the toolbar as the page's own controls, so that the toolbar is the header's and measures the room the
    // header gives it.
    const controls =
        trigger || customize ? (
            <>
                {trigger}
                {customize}
            </>
        ) : undefined;
    const actions = headerActions ? (
        <Suspense>
            <PageHeaderActions actions={headerActions} states={props.actionStates ?? {}} controls={controls} />
        </Suspense>
    ) : (
        controls
    );
    return [
        AppLayout,
        {
            title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
            breadcrumbs: breadcrumbItems(props.breadcrumbs),
            actions,
            headerFilters: filters && !dashboard.filtersInModal && (
                <DashboardFilters key={dashboard.url} {...filters} />
            ),
        },
    ];
};
