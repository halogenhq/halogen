import type { ComponentProps } from 'react';
import { ListTable } from '@/components/table/data-table';
import { clientTable } from '@/lib/client-table-features';

export function ClientDataTable(props: Omit<ComponentProps<typeof ListTable>, 'client'>) {
    return <ListTable {...props} client={clientTable} />;
}
