import {
    linkCacheTags,
    readStorage,
    removeStorage,
    translator,
    userStorageKey,
    writeStorage,
    type DashboardProps,
    type SharedProps,
} from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { lazy, Suspense, useEffect, useRef } from 'react';
import { Card, CardHeader, CardTitle } from '@/components/ui/card';
import { DashboardFilters, DashboardFiltersDialog } from '@/components/widgets/dashboard-filters';
import { Widgets } from '@/components/widgets/widget';
import type { LayoutProps } from '@/types';

type Props = DashboardProps;

// Loaded with the first dashboard that has header actions.
const PageHeaderActions = lazy(() =>
    import('@/components/actions/page-header-actions').then((module) => ({ default: module.PageHeaderActions })),
);

/**
 * A dashboard: its filters, above its widgets or in a modal from its header, and its widgets. The panel's home page
 * without a dashboard shows a card for each page of its navigation instead.
 */
export default function Dashboard({ dashboard, filters, filterErrors, optionLabels }: Props) {
    useRememberedFilters(dashboard, filterErrors);
    if (!dashboard) return <NavigationCards />;
    return (
        <div className="flex flex-col gap-6">
            {dashboard.filters && !dashboard.filtersInModal && (
                // The form starts again from the values that the server read once a visit changes them.
                <DashboardFilters
                    key={JSON.stringify(filters ?? {})}
                    dashboard={dashboard}
                    values={filters ?? {}}
                    errors={filterErrors ?? {}}
                    optionLabels={optionLabels ?? undefined}
                />
            )}
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        </div>
    );
}

/**
 * The filters that the user applied last, which the browser keeps per user and dashboard (D22) when the dashboard
 * remembers them: a visit without filters in its query string, such as from the sidebar, returns to them, while one
 * whose query string sets them shows those. Applying none forgets them, and invalid ones are never kept.
 */
function useRememberedFilters(dashboard: DashboardProps['dashboard'], errors: DashboardProps['filterErrors']) {
    const { url, props } = usePage<SharedProps>();
    const restored = useRef(false);
    const key = dashboard && userStorageKey('dashboard', props.auth.user?.id, dashboard.url);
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
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {panel.navigation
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
        <DashboardFiltersDialog
            key={JSON.stringify(props.filters ?? {})}
            dashboard={dashboard}
            values={props.filters ?? {}}
            errors={props.filterErrors ?? {}}
            optionLabels={props.optionLabels ?? undefined}
        />
    );
    const actions = dashboard?.headerActions?.length ? (
        <Suspense>
            <PageHeaderActions actions={dashboard.headerActions} />
        </Suspense>
    ) : undefined;
    return {
        title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
        actions:
            filters || actions ? (
                <div className="flex flex-wrap items-center gap-3">
                    {filters}
                    {actions}
                </div>
            ) : undefined,
    };
};
