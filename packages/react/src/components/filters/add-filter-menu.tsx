import type { Filter } from '@halogenhq/core';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export function AddFilterMenu({ filters, onAdd }: { filters: Filter[]; onAdd: (name: string) => void }) {
    const t = useTranslator();
    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <Button type="button" variant="outline" size="sm" className={cn('h-control-sm', controlSurface)} />
                }
            >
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
