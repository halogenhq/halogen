import {
    breadcrumbItems,
    linkCacheTags,
    readStorage,
    removeStorage,
    translator,
    userStorageKey,
    writeStorage,
    type DashboardProps,
    type FormStoreValues,
    type SharedProps,
} from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { lazy, useEffect, useRef, type ReactNode } from 'react';
import { SubNavigation } from '@/components/sub-navigation';
import { Suspense } from '@/components/suspense';
import { Card, CardHeader, CardTitle } from '@/components/ui/card';
import { DashboardFilters, DashboardFilterTrigger } from '@/components/widgets/dashboard-filters';
import { Widgets } from '@/components/widgets/widget';
import type { LayoutProps } from '@/types';

type Props = DashboardProps;

// Loaded with the first dashboard that has header actions.
const PageHeaderActions = lazy(() =>
    import('@/components/actions/page-header-actions').then((module) => ({ default: module.PageHeaderActions })),
);

/**
 * A dashboard: its filters, above its widgets or behind a Filters button in its header, and its widgets in a container
 * grid, beside the sub-navigation of the cluster that it joins. The panel's home page without a dashboard shows a card
 * for each page of its navigation instead.
 */
export default function Dashboard({ dashboard, filters, filterErrors, optionLabels, subNavigation }: Props) {
    useRememberedFilters(dashboard, filterErrors);
    if (!dashboard) return <NavigationCards />;
    return (
        <SubNavigation items={subNavigation}>
            <div className="flex flex-col gap-region">
                {dashboard.filters && !dashboard.filtersInModal && (
                    // The form starts again from the values that the server read once a visit changes them.
                    <DashboardFilters
                        key={JSON.stringify(filters ?? {})}
                        dashboard={dashboard}
                        values={(filters ?? {}) as FormStoreValues}
                        errors={filterErrors ?? {}}
                        optionLabels={optionLabels ?? undefined}
                    />
                )}
                <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
            </div>
        </SubNavigation>
    );
}

/**
 * The filters that the user applied last, which the browser keeps per user and dashboard (D22) when the dashboard
 * remembers them: a visit without filters in its query string, such as from the sidebar, returns to them, while one
 * whose query string sets them shows those. Applying none forgets them, and invalid ones are never kept.
 */
function useRememberedFilters(dashboard: DashboardProps['dashboard'], errors: DashboardProps['filterErrors']) {
    const { url, props } = usePage();
    const restored = useRef(false);
    const key = dashboard && userStorageKey('dashboard', props, dashboard.url);
    useEffect(() => {
        if (!dashboard || !key) return;
        if (!dashboard.persistFilters) return removeStorage(key);
        const current = filtersQuery(window.location.search);
        if (!restored.current) {
            restored.current = true;
            const stored = readStorage(key);
            if (current === '' && stored) {
                router.visit(`${dashboard.url}?${stored}`, {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                });
                return;
            }
        }
        if (current === '') removeStorage(key);
        else if (Object.keys(errors ?? {}).length === 0) writeStorage(key, current);
    }, [url]);
}

/** The part of a query string that holds a dashboard's filters, `filters[from]=…`. */
function filtersQuery(search: string) {
    const params = new URLSearchParams(search);
    return new URLSearchParams([...params].filter(([name]) => name.startsWith('filters['))).toString();
}

function NavigationCards() {
    const { panel } = usePage().props;
    return (
        <div className="tile-grid">
            {(panel.navigation ?? [])
                .flatMap((group) => group.items)
                .map((item) => (
                    <Link key={item.url} href={item.url} prefetch cacheTags={linkCacheTags(panel.path, item.url)}>
                        <Card className="transition-colors hover:bg-accent">
                            <CardHeader>
                                <CardTitle>{item.label}</CardTitle>
                            </CardHeader>
                        </Card>
                    </Link>
                ))}
        </div>
    );
}

Dashboard.layout = (props: Props & SharedProps): LayoutProps => {
    const { dashboard } = props;
    const filters = dashboard?.filters && dashboard.filtersInModal && (
        <DashboardFilterTrigger
            key={JSON.stringify(props.filters ?? {})}
            dashboard={dashboard}
            values={(props.filters ?? {}) as FormStoreValues}
            errors={props.filterErrors ?? {}}
            optionLabels={props.optionLabels ?? undefined}
        />
    );
    const actions = dashboard?.headerActions?.length ? (
        <Suspense>
            <PageHeaderActions actions={dashboard.headerActions} states={props.actionStates ?? {}} />
        </Suspense>
    ) : undefined;
    return {
        title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
        breadcrumbs: breadcrumbItems(props.breadcrumbs),
        actions: filters || actions ? <DashboardHeader filters={filters} actions={actions} /> : undefined,
    };
};

/** The dashboard's header controls: its filters' trigger, then its actions, which take the rest of the row. */
function DashboardHeader({ filters, actions }: { filters: ReactNode; actions: ReactNode }) {
    return (
        <div className="flex min-w-0 flex-1 items-center justify-end gap-2">
            {filters && <div className="flex-none">{filters}</div>}
            {actions && <div className="flex min-w-0 flex-1 justify-end">{actions}</div>}
        </div>
    );
}
