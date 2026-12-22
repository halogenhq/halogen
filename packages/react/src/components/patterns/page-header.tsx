import { createContext, use, type ComponentProps, type ReactNode } from 'react';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

const InPageHeader = createContext(false);

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): boolean {
    const isInHeader = use(InPageHeader);
    return useIsBelow('sm') && isInHeader;
}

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
                <div className="page-header-text">
                    <div className="empty:hidden">{beforeHeading}</div>
                    <h1 {...headingProps} className={cn('page-title', headingProps?.className)}>
                        {title}
                    </h1>
                    <div className="page-header-description empty:hidden">
                        {description && <p className="mt-1 text-sm text-pretty text-muted-foreground">{description}</p>}
                        {afterHeading}
                    </div>
                </div>
                {actions && (
                    <div className="page-header-actions">
                        <InPageHeader value>{actions}</InPageHeader>
                    </div>
                )}
            </div>
            {filters && <div className="min-w-0 pt-2">{filters}</div>}
        </div>
    );
}
