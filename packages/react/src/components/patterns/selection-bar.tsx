import { XIcon } from 'lucide-react';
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
    return (
        <div role="region" aria-label={label} className={cn('selection-bar', className)}>
            <span data-selection-count="" role="status">
                {count}
            </span>
            {selectAll && (
                <Button
                    variant="link"
                    size="sm"
                    className="relative h-control-sm flex-none px-1 hit-area"
                    onClick={selectAll.onSelect}
                >
                    {selectAll.label}
                </Button>
            )}
            <Toolbar
                items={actions}
                label={t('table.actions.open_bulk')}
                size="sm"
                className="min-w-control-sm flex-1 justify-end gap-1"
            />
            <Button
                variant="ghost"
                iconOnly
                size="sm"
                className="relative size-control-sm flex-none hit-area"
                aria-label={t('table.selection.clear')}
                onClick={onClear}
            >
                <XIcon aria-hidden="true" />
            </Button>
        </div>
    );
}
