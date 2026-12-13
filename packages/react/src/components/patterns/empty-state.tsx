import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

/** What fills a region that has no content yet: an icon, a title, a description and the actions that fill it. */
export function EmptyState({
    icon,
    title,
    description,
    actions,
    className,
}: {
    icon?: ReactNode;
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    className?: string;
}) {
    return (
        <div data-halogen-empty-state="" className={cn('empty-state', className)}>
            {icon && (
                <div data-empty-state-icon="" aria-hidden="true">
                    {icon}
                </div>
            )}
            <div>
                <h2 className="empty-state-title">{title}</h2>
                {description && <p className="empty-state-description">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap justify-center gap-2">{actions}</div>}
        </div>
    );
}
