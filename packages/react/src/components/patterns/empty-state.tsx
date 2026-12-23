import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export function EmptyState({
    size,
    icon,
    title,
    titleAs: Title = 'h2',
    description,
    actions,
    end,
    className,
}: {
    // `compact` in a small region, such as a side panel or a widget.
    size?: 'compact';
    icon?: ReactNode;
    title: ReactNode;
    // `p` where a heading names the region already.
    titleAs?: 'h2' | 'h3' | 'p';
    description?: ReactNode;
    actions?: ReactNode;
    // What follows the actions, such as a render hook's content.
    end?: ReactNode;
    className?: string;
}) {
    return (
        <div data-halogen-empty-state="" data-size={size} className={cn('empty-state', className)}>
            {icon && (
                <div data-empty-state-icon="" aria-hidden="true">
                    {icon}
                </div>
            )}
            <div>
                <Title data-empty-state-title="">{title}</Title>
                {description && <p className="max-w-md text-sm text-pretty text-muted-foreground">{description}</p>}
            </div>
            {actions && <div className="flex flex-wrap justify-center gap-2">{actions}</div>}
            {end}
        </div>
    );
}
