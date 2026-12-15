import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export function EmptyState({
    icon,
    title,
    titleAs: Title = 'h2',
    description,
    actions,
    className,
}: {
    icon?: ReactNode;
    title: ReactNode;
    // `p` where a heading names the region already.
    titleAs?: 'h2' | 'p';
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
                <Title className="text-section-title">{title}</Title>
                {description && <p className="max-w-md text-sm text-pretty text-muted-foreground">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap justify-center gap-2">{actions}</div>}
        </div>
    );
}
