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
import { lazy, useEffect, useRef } from 'react';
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

// The panel's home page without a dashboard shows a card for each page of its navigation instead.
export default function Dashboard({ dashboard, filterErrors, subNavigation }: Props) {
    useRememberedFilters(dashboard, filterErrors);
    if (!dashboard) return <NavigationCards />;
    return (
        <SubNavigation items={subNavigation}>
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        </SubNavigation>
    );
}

// A visit without filters in its query string returns to the ones last applied (D22); applying none forgets them.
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
    const filters = dashboard?.filters && {
        // The form starts again from the values that the server read once a visit changes them.
        key: JSON.stringify(props.filters ?? {}),
        dashboard,
        values: (props.filters ?? {}) as FormStoreValues,
        errors: props.filterErrors ?? {},
        optionLabels: props.optionLabels ?? undefined,
    };
    const trigger = filters && dashboard.filtersInModal && <DashboardFilterTrigger {...filters} />;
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
    return {
        title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
        breadcrumbs: breadcrumbItems(props.breadcrumbs),
        actions:
            filters && !dashboard.filtersInModal ? (
                <div className="flex min-w-0 flex-1 items-end justify-end gap-2">
                    <DashboardFilters {...filters} />
                    {actions && <div className="flex min-w-0 flex-1 justify-end">{actions}</div>}
                </div>
            ) : (
                actions
            ),
    };
};
