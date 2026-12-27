import { MoreHorizontalIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

// A row's own menu while the rows move, whose items do what a drag does for who can't drag.
export function RowMovesMenu({ title, children }: { title: string; children: ReactNode }) {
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
