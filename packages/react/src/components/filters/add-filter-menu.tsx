import type { Filter } from '@halogenhq/core';
import { useRef, type ReactElement } from 'react';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    onAdd: (name: string) => void;
    // Whether what adding the filter opens takes the focus, rather than the button.
    movesFocus?: (filter: Filter) => boolean;
    // The button, whose words the menu gives.
    trigger: ReactElement;
};

export function AddFilterMenu({ filters, onAdd, movesFocus, trigger }: Props) {
    const t = useTranslator();
    // Escape and a click outside add nothing, so they give the focus back to the button.
    const moves = useRef(false);
    const button = useRef<HTMLButtonElement>(null);
    return (
        <DropdownMenu onOpenChange={(open) => open && (moves.current = false)}>
            <DropdownMenuTrigger ref={button} render={trigger}>
                {t('table.filters.add')}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" finalFocus={() => (moves.current ? null : button.current)}>
                <DropdownMenuGroup>
                    {filters.map((filter) => (
                        <DropdownMenuItem
                            key={filter.name}
                            onClick={() => {
                                moves.current = movesFocus?.(filter) ?? false;
                                onAdd(filter.name);
                            }}
                        >
                            {filter.label}
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
