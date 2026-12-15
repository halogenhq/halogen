import {
    breadcrumbItems,
    linkCacheTags,
    readJson,
    removeStorage,
    translator,
    userStorageKey,
    writeJson,
    type DashboardProps,
    type FormValues,
    type SharedProps,
} from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef } from 'react';
import { SubNavigation } from '@/components/sub-navigation';
import { Suspense } from '@/components/suspense';
import { Card, CardHeader, CardTitle } from '@/components/ui/card';
import { DashboardFilters, DashboardFilterTrigger } from '@/components/widgets/dashboard-filters';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import type { PageLayout } from '@/types';

type Props = DashboardProps;

// Loaded with the first dashboard that has header actions.
const PageHeaderActions = lazyExport(() => import('@/components/actions/page-header-actions'), 'PageHeaderActions');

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
    const remember = useEffectEvent(() => {
        if (!dashboard || !key) return;
        if (!dashboard.persistFilters) return removeStorage(key);
        const current = filtersQuery(window.location.search);
        if (!restored.current) {
            restored.current = true;
            const stored = readJson(key, 'text');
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
        else if (Object.keys(errors ?? {}).length === 0) writeJson(key, current, 'text');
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

Dashboard.layout = (props: Props & SharedProps): PageLayout => {
    const { dashboard } = props;
    const filters = dashboard?.filters && {
        dashboard,
        values: (props.filters ?? {}) as FormValues,
        errors: props.filterErrors ?? {},
        optionLabels: props.optionLabels ?? undefined,
    };
    const trigger = filters && dashboard.filtersInModal && <DashboardFilterTrigger key={dashboard.url} {...filters} />;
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
                <DashboardFilters key={dashboard.url} {...filters} />
            ),
        },
    ];
};
