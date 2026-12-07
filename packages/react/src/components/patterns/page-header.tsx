import { cn } from 'cn';
import type { ReactNode } from 'react';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';

/**
 * A page's header: its breadcrumbs, then its title and description beside its actions, which a toolbar holds and moves
 * into its "More" menu as the header narrows, the primary action first.
 */
export function PageHeader({
    breadcrumbs,
    title,
    description,
    actions = [],
    actionsLabel,
    className,
}: {
    breadcrumbs?: ReactNode;
    title: ReactNode;
    description?: ReactNode;
    actions?: ToolbarItem[];
    /** The accessible name of the actions' toolbar. */
    actionsLabel?: string;
    className?: string;
}) {
    return (
        <header className={cn('page-header', className)}>
            {breadcrumbs}
            <div className="page-header-row">
                <div className="min-w-0">
                    <h1 className="page-title">{title}</h1>
                    {description && <p className="page-description">{description}</p>}
                </div>
                {actions.length > 0 && <Toolbar items={actions} label={actionsLabel} className="flex-1 justify-end" />}
            </div>
        </header>
    );
}
