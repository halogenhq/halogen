import type { ComponentProps, ReactNode } from 'react';
import { cn } from '@/lib/cn';

// No landmark: the bar above the page is the page's banner.
export function PageHeader({
    breadcrumbs,
    title,
    description,
    actions,
    filters,
    beforeHeading,
    afterHeading,
    headingProps,
    className,
    ...props
}: Omit<ComponentProps<'div'>, 'title'> & {
    breadcrumbs?: ReactNode;
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    filters?: ReactNode;
    beforeHeading?: ReactNode;
    afterHeading?: ReactNode;
    // Such as the id and the ref that the layout focuses after a visit.
    headingProps?: ComponentProps<'h1'>;
}) {
    return (
        <div className={cn('@container flex min-w-0 flex-col gap-2', className)} {...props}>
            {breadcrumbs}
            <div className="page-header-row">
                <div className="min-w-0">
                    {beforeHeading}
                    <h1 {...headingProps} className={cn('page-title', headingProps?.className)}>
                        {title}
                    </h1>
                    {description && <p className="mt-1 text-sm text-pretty text-muted-foreground">{description}</p>}
                    {afterHeading}
                </div>
                {actions && <div className="page-header-actions">{actions}</div>}
            </div>
            {filters && <div className="min-w-0 pt-2">{filters}</div>}
        </div>
    );
}
