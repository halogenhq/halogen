import { XIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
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
                    className="relative hit-area h-control-sm text-primary-text link-underline"
                    onClick={selectAll.onSelect}
                >
                    {selectAll.label}
                </Button>
            )}
            <Toolbar items={actions} label={t('table.actions.open_bulk')} size="sm" className="flex-1 justify-end" />
            <Button
                variant="ghost"
                size="icon-sm"
                className="relative hit-area size-control-sm"
                aria-label={t('table.selection.clear')}
                onClick={onClear}
            >
                <XIcon aria-hidden="true" />
            </Button>
        </div>
    );
}
