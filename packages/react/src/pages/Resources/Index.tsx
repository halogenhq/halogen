import { Link, usePage } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { DataTable } from '@/components/data-table';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/app-layout';
import type { Records, Resource, TableQuery } from '@/types';

type Props = {
    resource: Resource;
    records: Records;
    query: TableQuery;
    canCreate: boolean;
};

export default function Index({ resource, records, query, canCreate }: Props) {
    const { panel } = usePage().props;

    return (
        <AppLayout
            title={resource.navigationLabel}
            actions={
                canCreate && (
                    <Button render={<Link href={`${panel.path}/${resource.slug}/create`} />}>
                        <PlusIcon />
                        New {resource.modelLabel}
                    </Button>
                )
            }
        >
            <DataTable resource={resource} records={records} query={query} />
        </AppLayout>
    );
}
