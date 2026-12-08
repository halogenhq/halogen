import { cn } from 'cn';
import type { ComponentProps, ReactNode } from 'react';

/**
 * A page's header: its breadcrumbs, then its title and description beside its actions, which share the row with the
 * title once the header holds both and sit under it otherwise. The actions are a toolbar of their own, as the panel's
 * header actions are, which moves what doesn't fit into its "More" menu. It is no landmark: the bar above the page is
 * the page's banner.
 */
export function PageHeader({
    breadcrumbs,
    title,
    description,
    actions,
    headingProps,
    className,
    ...props
}: Omit<ComponentProps<'div'>, 'title'> & {
    breadcrumbs?: ReactNode;
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    /** The heading's own attributes, such as the id and the ref that the layout focuses after a visit. */
    headingProps?: ComponentProps<'h1'>;
}) {
    return (
        <div className={cn('page-header', className)} {...props}>
            {breadcrumbs}
            <div className="page-header-row">
                <div className="min-w-0">
                    <h1 {...headingProps} className={cn('page-title', headingProps?.className)}>
                        {title}
                    </h1>
                    {description && <p className="page-description">{description}</p>}
                </div>
                {actions && <div className="page-header-actions">{actions}</div>}
            </div>
        </div>
    );
}
