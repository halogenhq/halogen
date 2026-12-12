import { XIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * The bar that takes a list's toolbar's place while records are selected: how many, the offer to select every match,
 * the bulk actions in a toolbar that moves what doesn't fit into its "More" menu, and a button that clears the
 * selection.
 */
export function SelectionBar({
    count,
    label,
    selectAll,
    actions = [],
    onClear,
    className,
}: {
    /** How many are selected, worded, such as "3 selected". */
    count: string;
    /** The bar's accessible name. */
    label: string;
    /** The offer to select every record that matches, when the selection doesn't hold them all. */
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
                <Button variant="link" size="sm" className="text-primary-text" onClick={selectAll.onSelect}>
                    {selectAll.label}
                </Button>
            )}
            <Toolbar items={actions} label={t('table.actions.open_bulk')} className="flex-1 justify-end" />
            <Button
                variant="ghost"
                size="icon-sm"
                className="relative hit-area"
                aria-label={t('table.selection.clear')}
                onClick={onClear}
            >
                <XIcon aria-hidden="true" />
            </Button>
        </div>
    );
}
