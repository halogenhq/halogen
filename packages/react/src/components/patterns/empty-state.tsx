import type { ReactNode } from 'react';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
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
        <Empty data-halogen-empty-state="" className={cn(size !== 'compact' && 'py-12', className)}>
            <EmptyHeader>
                {icon && (
                    <EmptyMedia variant="icon" aria-hidden="true">
                        {icon}
                    </EmptyMedia>
                )}
                <EmptyTitle>
                    <Title>{title}</Title>
                </EmptyTitle>
                {description && <EmptyDescription>{description}</EmptyDescription>}
            </EmptyHeader>
            {actions && <EmptyContent className="flex-row flex-wrap justify-center">{actions}</EmptyContent>}
            {end}
        </Empty>
    );
}
