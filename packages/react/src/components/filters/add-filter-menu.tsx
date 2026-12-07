import type { Filter } from '@halogenhq/core';
import { PlusIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';

/** The "Add filter" menu of the filters that don't show while another is always on, each of which it shows. */
export function AddFilterMenu({ filters, onAdd }: { filters: Filter[]; onAdd: (name: string) => void }) {
    const t = useTranslator();
    return (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button type="button" variant="outline" size="sm" />}>
                <PlusIcon />
                {t('table.filters.add')}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
                {filters.map((filter) => (
                    <DropdownMenuItem key={filter.name} onClick={() => onAdd(filter.name)}>
                        {filter.label}
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
