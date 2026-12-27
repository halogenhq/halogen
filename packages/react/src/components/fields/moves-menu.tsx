import { MoreHorizontalIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { SortableMove } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

// A row's own menu, whose items do what a drag does for who can't drag.
export function MovesMenu({ title, children }: { title: string; children: ReactNode }) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    return (
        <div className="flex justify-end">
            <DropdownMenu presentation={phone ? 'sheet' : 'popover'}>
                <DropdownMenuTrigger
                    render={
                        <Button variant="ghost" size="icon-sm" aria-label={t('table.actions.open_for', { title })} />
                    }
                >
                    <MoreHorizontalIcon aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="responsive-dialog data-[presentation=popover]:w-max!">
                    {children}
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    );
}

// The two moves of a list's item.
export function SortableMoves({ value }: { value: string }) {
    const t = useTranslator();
    const move = (by: number, label: string) => (
        <SortableMove
            item={value}
            by={by}
            render={(props, { disabled }) => (
                <DropdownMenuItem {...props} disabled={disabled}>
                    {label}
                </DropdownMenuItem>
            )}
        />
    );
    return (
        <>
            {move(-1, t('table.reorder.move_up'))}
            {move(1, t('table.reorder.move_down'))}
        </>
    );
}
