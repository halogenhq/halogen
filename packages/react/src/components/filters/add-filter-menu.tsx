import type { Filter } from '@halogenhq/core';
import type { ReactElement } from 'react';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    onAdd: (name: string) => void;
    // What the filter opens takes the focus, rather than the button.
    movesFocus?: boolean;
    // The button, whose words the menu gives.
    trigger: ReactElement;
};

export function AddFilterMenu({ filters, onAdd, movesFocus = false, trigger }: Props) {
    const t = useTranslator();
    return (
        <DropdownMenu>
            <DropdownMenuTrigger render={trigger}>{t('table.filters.add')}</DropdownMenuTrigger>
            <DropdownMenuContent align="start" finalFocus={movesFocus ? 'none' : undefined}>
                {filters.map((filter) => (
                    <DropdownMenuItem key={filter.name} onClick={() => onAdd(filter.name)}>
                        {filter.label}
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
