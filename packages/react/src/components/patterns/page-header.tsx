import { createContext, use, type ComponentProps, type ReactNode } from 'react';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

const InPageHeader = createContext(false);

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): boolean {
    const isInHeader = use(InPageHeader);
    return useIsBelow('sm') && isInHeader;
}

// The same actions in a bar at the bottom of a phone's window, within the thumb's reach once the title has scrolled
// away. A form's own bar, which holds the page's save, takes its place.
export function PageActionsBar({ children }: { children: ReactNode }) {
    return (
        <div
            data-page-actions-bar=""
            className="fixed inset-x-0 bottom-0 z-20 flex items-center justify-end gap-2 border-t bg-background px-4 pt-2 pb-[calc(env(safe-area-inset-bottom)+0.5rem)] empty:hidden [:root:has([data-sticky-action-bar])_&]:hidden [&>[role=group]]:justify-end"
        >
            <InPageHeader value>{children}</InPageHeader>
        </div>
    );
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
        <div className={cn('flex min-w-0 flex-col gap-1', className)} {...props}>
            {breadcrumbs}
            <div className="empty:hidden">{beforeHeading}</div>
            {/* The actions' share of the row is the same however many fit, since their toolbar measures it. */}
            <div className="flex min-w-0 flex-wrap items-start justify-between gap-x-4 gap-y-2 sm:flex-nowrap">
                <h1
                    {...headingProps}
                    className={cn(
                        'min-w-0 flex-[1_1_9rem] text-xl font-semibold tracking-tight wrap-anywhere outline-none sm:flex-initial sm:text-2xl',
                        // Level with the buttons, which a coarse pointer makes 44 px high.
                        actions && 'pointer-coarse:mt-2 sm:pointer-coarse:mt-1.5',
                        headingProps?.className,
                    )}
                >
                    {title}
                </h1>
                {actions && (
                    <div className="flex max-w-full min-w-0 items-center justify-end gap-2 empty:hidden sm:flex-[1_1_40%] [&>[role=group]]:min-w-0 [&>[role=group]]:flex-auto [&>[role=group]]:justify-end">
                        <InPageHeader value>{actions}</InPageHeader>
                    </div>
                )}
            </div>
            {description && <p className="text-sm text-pretty text-muted-foreground">{description}</p>}
            <div className="empty:hidden">{afterHeading}</div>
            {filters && <div className="min-w-0 pt-3">{filters}</div>}
        </div>
    );
}
