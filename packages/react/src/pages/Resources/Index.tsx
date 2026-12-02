import { Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { DataTable } from '@/components/data-table';
import { Button } from '@/components/ui/button';
import type { LayoutProps, Records, Resource, SharedData, TableQuery } from '@/types';

type Props = {
    resource: Resource;
    records: Records;
    query: TableQuery;
    canCreate: boolean;
};

export default function Index({ resource, records, query }: Props) {
    return <DataTable resource={resource} records={records} query={query} />;
}

Index.layout = ({ resource, canCreate, panel }: Props & SharedData): LayoutProps => ({
    title: resource.navigationLabel,
    actions: canCreate && (
        <Button render={<Link href={`${panel.path}/${resource.slug}/create`} />}>
            <PlusIcon />
            New {resource.modelLabel}
        </Button>
    ),
});
