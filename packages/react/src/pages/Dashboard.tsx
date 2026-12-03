import { Link, usePage } from '@inertiajs/react';
import { Card, CardHeader, CardTitle } from '@/components/ui/card';
import { DashboardFilters } from '@/components/widgets/dashboard-filters';
import { Widgets } from '@/components/widgets/widget';
import { linkCacheTags } from '@/lib/cache-tags';
import type { FormStoreValues } from '@/lib/form-store';
import { translator } from '@/lib/i18n';
import type { Dashboard as DashboardSchema, LayoutProps, SharedData } from '@/types';

type Props = {
    /** The panel's dashboard, when it registers one. */
    dashboard?: DashboardSchema;
    filters?: FormStoreValues;
    filterErrors?: Record<string, string>;
};

/**
 * The panel's home page: its dashboard's filters and widgets, or, for a panel without a dashboard, a card for each
 * page of its navigation.
 */
export default function Dashboard({ dashboard, filters = {}, filterErrors = {} }: Props) {
    if (!dashboard) return <NavigationCards />;
    return (
        <div className="flex flex-col gap-6">
            {dashboard.filters && (
                // The form starts again from the values that the server read once a visit changes them.
                <DashboardFilters
                    key={JSON.stringify(filters)}
                    form={dashboard.filters}
                    values={filters}
                    errors={filterErrors}
                />
            )}
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        </div>
    );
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

Dashboard.layout = (props: Props & SharedData): LayoutProps => ({
    title: props.dashboard?.title ?? translator(props)('pages.dashboard.title'),
});
