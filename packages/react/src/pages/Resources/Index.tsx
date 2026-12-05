import { PlusIcon } from 'lucide-react';
import { useMemo } from 'react';
import { CreateLink } from '@/components/create-link';
import { DataTable } from '@/components/data-table';
import { Widgets, widgetProp } from '@/components/widgets/widget';
import { Button } from '@/components/ui/button';
import { translator } from '@/lib/i18n';
import type {
    BulkActionNames,
    Filter,
    LayoutProps,
    RecordAbilities,
    RecordActionStates,
    RecordUrls,
    Records,
    Resource,
    SharedData,
    TableQuery,
    Widget,
} from '@/types';

type Props = {
    resource: Resource;
    /** The table's filters with their related records, which each visit reads again, unlike the kept schema. */
    filters?: Filter[] | null;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    query: TableQuery;
    tabCounts?: Record<string, number> | null;
    canCreate: boolean;
    /** The widgets above and below the table, which read its query. */
    headerWidgets: Widget[];
    footerWidgets: Widget[];
};

export default function Index({
    resource: schema,
    filters,
    records,
    can,
    recordUrls,
    recordActions,
    bulkActions,
    query,
    tabCounts,
    canCreate,
    headerWidgets,
    footerWidgets,
}: Props) {
    // The widgets read the table's query, so each visit that changes it reloads their data with the records.
    const widgetProps = [...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name));
    const resource = useMemo(
        () => (filters ? { ...schema, table: { ...schema.table, filters } } : schema),
        [schema, filters],
    );
    return (
        <div className="flex flex-col gap-6">
            <Widgets widgets={headerWidgets} />
            <DataTable
                resource={resource}
                records={records}
                can={can}
                recordUrls={recordUrls}
                recordActions={recordActions}
                bulkActions={bulkActions}
                query={query}
                tabCounts={tabCounts}
                canCreate={canCreate}
                queryProps={widgetProps}
            />
            <Widgets widgets={footerWidgets} />
        </div>
    );
}

Index.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, canCreate, panel } = props;
    return {
        title: resource.navigationLabel,
        maxContentWidth: resource.maxContentWidth,
        actions: canCreate && (
            <Button render={<CreateLink href={`${panel.path}/${resource.slug}/create`} />}>
                <PlusIcon />
                {translator(props)('resources.actions.new', { label: resource.modelLabel })}
            </Button>
        ),
    };
};
