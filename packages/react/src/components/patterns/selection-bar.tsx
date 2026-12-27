import { announce } from '@ui-sdk/core';
import { XIcon } from 'lucide-react';
import { useEffect, useEffectEvent } from 'react';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export function SelectionBar({
    count,
    label,
    selectAll,
    actions = [],
    onClear,
    className,
}: {
    // Worded, such as "3 selected".
    count: string;
    label: string;
    selectAll?: { label: string; onSelect: () => void };
    actions?: ToolbarItem[];
    onClear: () => void;
    className?: string;
}) {
    const t = useTranslator();
    // A status that comes with its text says nothing. Its later changes speak for themselves.
    const introduce = useEffectEvent(() => announce(count));
    useEffect(() => introduce(), []);
    return (
        <div role="region" aria-label={label} className={cn('flex min-w-0 items-center gap-2 text-sm', className)}>
            <span role="status" className="min-w-0 truncate font-medium tabular-nums">
                {count}
            </span>
            {selectAll && (
                <Button variant="link" size="sm" className="flex-none px-1" onClick={selectAll.onSelect}>
                    {selectAll.label}
                </Button>
            )}
            <Toolbar
                items={actions}
                label={t('table.actions.open_bulk')}
                size="sm"
                className="min-w-7 flex-1 justify-end gap-1"
            />
            <Button
                variant="ghost"
                size="icon-sm"
                className="flex-none"
                aria-label={t('table.selection.clear')}
                onClick={onClear}
            >
                <XIcon aria-hidden="true" />
            </Button>
        </div>
    );
}
