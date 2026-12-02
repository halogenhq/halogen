import { Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { DataTable } from '@/components/data-table';
import { Button } from '@/components/ui/button';
import { translator } from '@/lib/i18n';
import type {
    BulkActionNames,
    LayoutProps,
    RecordAbilities,
    RecordActionStates,
    RecordUrls,
    Records,
    Resource,
    SharedData,
    TableQuery,
} from '@/types';

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    query: TableQuery;
    tabCounts?: Record<string, number> | null;
    canCreate: boolean;
};

export default function Index({
    resource,
    records,
    can,
    recordUrls,
    recordActions,
    bulkActions,
    query,
    tabCounts,
    canCreate,
}: Props) {
    return (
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
        />
    );
}

Index.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, canCreate, panel } = props;
    return {
        title: resource.navigationLabel,
        actions: canCreate && (
            <Button render={<Link href={`${panel.path}/${resource.slug}/create`} />}>
                <PlusIcon />
                {translator(props)('resources.actions.new', { label: resource.modelLabel })}
            </Button>
        ),
    };
};
