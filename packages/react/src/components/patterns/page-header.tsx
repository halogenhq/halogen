import { createContext, use, type ComponentProps, type ReactNode } from 'react';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

const InPageHeader = createContext(false);

// A page's own actions are a step larger than the controls of its lists and forms.
export function useIsPageHeader(): boolean {
    return use(InPageHeader);
}

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): boolean {
    const isInHeader = use(InPageHeader);
    return useIsBelow('sm') && isInHeader;
}

// The same actions in a bar at the bottom of a phone's window, within the thumb's reach: at their own width once the
// title has scrolled away, or as a dock that is always there, whose main action fills it. A form's own bar, which holds
// the page's save, takes its place.
export function PageActionsBar({ isDock = false, children }: { isDock?: boolean; children: ReactNode }) {
    return (
        <div
            data-page-actions-bar=""
            className={cn(
                'fixed inset-x-0 bottom-0 z-20 flex items-center justify-end gap-2 border-t bg-background px-3 pt-2.5 pb-[calc(env(safe-area-inset-bottom)+(--spacing(2.5)))] empty:hidden [:root:has([data-sticky-action-bar])_&]:hidden',
                isDock
                    ? '[&_[data-toolbar-primary]]:flex-1 [&_[data-toolbar-primary]>*]:flex-1 [&>[role=group]]:flex-1'
                    : '[&>[role=group]]:justify-end',
            )}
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
    // The filters of a page without actions take the place of them, on the title's line where it has the room.
    const joins = !!filters && !actions;
    return (
        <div className={cn('flex min-w-0 flex-col gap-1', className)} {...props}>
            {breadcrumbs}
            <div className="empty:hidden">{beforeHeading}</div>
            {/* The actions' share of the row is the same however many fit, since their toolbar measures it. */}
            <div className={cn(joins && 'flex min-w-0 flex-wrap items-center justify-between gap-x-6 gap-y-3')}>
                <div
                    className={cn(
                        'grid min-w-0 gap-x-4 gap-y-0.5 sm:gap-y-1',
                        actions &&
                            'grid-cols-[minmax(0,1fr)_auto] sm:grid-cols-[minmax(0,max-content)_minmax(40%,1fr)]',
                    )}
                >
                    <h1
                        {...headingProps}
                        className={cn(
                            'min-w-0 self-center text-[1.75rem]/8.5 font-semibold tracking-tight wrap-anywhere outline-none sm:text-3xl',
                            headingProps?.className,
                        )}
                    >
                        {title}
                    </h1>
                    {actions && (
                        // Level with a title of one line and its description, and there too beside a title that wraps, so
                        // that the links to the next record keep their place.
                        <div
                            className={cn(
                                'flex max-w-full min-w-0 items-center justify-end gap-2 empty:hidden sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:self-start [&>[role=group]]:min-w-0 [&>[role=group]]:flex-auto [&>[role=group]]:justify-end',
                                description && 'sm:min-h-15',
                            )}
                        >
                            <InPageHeader value>{actions}</InPageHeader>
                        </div>
                    )}
                    {description && (
                        <p className="col-span-full text-sm text-pretty text-muted-foreground sm:col-span-1">
                            {description}
                        </p>
                    )}
                </div>
                {joins && <div className="max-w-full min-w-0">{filters}</div>}
            </div>
            <div className="empty:hidden">{afterHeading}</div>
            {filters && !joins && <div className="min-w-0 pt-3">{filters}</div>}
        </div>
    );
}
