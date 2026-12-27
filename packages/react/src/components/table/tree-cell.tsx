import type { TreePlace } from '@halogenhq/core/table';
import { ChevronRightIcon } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    place: TreePlace;
    title: string;
    onToggle: (open: boolean) => void;
    // The row takes the focus, and its arrow keys open and close the branch. A row that moves has only this button.
    focusable: boolean;
    children: ReactNode;
};

export function TreeCell({ place, title, onToggle, focusable, children }: Props) {
    const t = useTranslator();
    const { level, isBranch, isOpen, isParentHidden } = place;
    return (
        <div data-tree-cell="" className="tree-cell" style={{ '--tree-level': level - 1 } as CSSProperties}>
            {isBranch ? (
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-xs"
                    data-tree-toggle=""
                    tabIndex={focusable ? undefined : -1}
                    aria-label={t(isOpen ? 'table.tree.hide' : 'table.tree.show', { title })}
                    onClick={() => onToggle(!isOpen)}
                >
                    <ChevronRightIcon
                        aria-hidden="true"
                        className={cn('transition-transform duration-100', isOpen ? 'rotate-90' : 'rtl:rotate-180')}
                    />
                </Button>
            ) : (
                <span aria-hidden="true" data-tree-toggle="" className="size-6 shrink-0" />
            )}
            <div className="min-w-0 flex-1">
                {children}
                {isParentHidden && (
                    <span className="block text-xs text-muted-foreground">{t('table.tree.hidden_parent')}</span>
                )}
            </div>
        </div>
    );
}
