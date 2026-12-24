import {
    createContext,
    use,
    useCallback,
    useLayoutEffect,
    useMemo,
    useState,
    type ComponentProps,
    type ReactNode,
} from 'react';
import { createPortal } from 'react-dom';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

const InPageHeader = createContext(false);

// The share of the title's line that the actions keep beside a long title.
const ACTIONS_SHARE = 0.3;

// Keeps for the actions of a page's header only what their `toolbar` takes of their share, so that the title has the
// rest. The share follows the row's width and never the title, so the links beside the toolbar keep their place.
export function fitActions(cell: HTMLElement, toolbar: HTMLElement, taken: (room: number) => number) {
    const row = cell.parentElement!;
    const gap = Number.parseFloat(getComputedStyle(cell).columnGap) || 0;
    // An action's open dialog is among them, in the top layer.
    const beside = [...cell.children]
        .filter((child) => child !== toolbar && !child.hasAttribute('popover'))
        .map((child) => child.getBoundingClientRect().width)
        .reduce((sum, width) => sum + (width && width + gap), 0);
    const own = taken(row.clientWidth * ACTIONS_SHARE - beside);
    // A pixel more, since the toolbar reads its room in whole pixels.
    row.style.setProperty('--actions-width', `${Math.ceil(beside + own) + 1}px`);
    row.style.setProperty('--toolbar-width', `${Math.ceil(own)}px`);
}

// A page's own actions are a step larger than the controls of its lists and forms.
export function useIsPageHeader(): boolean {
    return use(InPageHeader);
}

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): boolean {
    const isInHeader = use(InPageHeader);
    return useIsBelow('sm') && isInHeader;
}

type Dock = {
    // Where a form's bar takes the page's actions.
    slot: HTMLElement | null;
    setSlot: (slot: HTMLElement | null) => void;
    // Where the page's main region holds a bar of the actions' own, so that a landmark holds it.
    region: HTMLElement | null;
    setRegion: (region: HTMLElement | null) => void;
    // Marks the actions as docked until it is called back.
    hold: () => () => void;
};

const PageDock = createContext<Dock | null>(null);
const IsDocked = createContext(false);

// Around the header and the page, which share a phone's bar.
export function PageDockProvider({ children }: { children: ReactNode }) {
    const [slot, setSlot] = useState<HTMLElement | null>(null);
    const [region, setRegion] = useState<HTMLElement | null>(null);
    const [holds, setHolds] = useState(0);
    const hold = useCallback(() => {
        setHolds((count) => count + 1);
        return () => setHolds((count) => count - 1);
    }, []);
    const dock = useMemo(() => ({ slot, setSlot, region, setRegion, hold }), [slot, region, hold]);
    return (
        <PageDock value={dock}>
            <IsDocked value={holds > 0}>{children}</IsDocked>
        </PageDock>
    );
}

// Whether the header's actions have taken their place in a phone's bar, so that the layout moves none as it scrolls.
export function useIsDocked(): boolean {
    return use(IsDocked);
}

// On a phone, the end of a form's bar takes the page's actions, folded into their menu.
export function PageActionsSlot() {
    const setSlot = use(PageDock)?.setSlot;
    const isPhone = useIsBelow('sm');
    return isPhone && setSlot && <div ref={setSlot} className="flex empty:hidden" />;
}

// The end of the page's main region, which takes the bar of its actions.
export function PageActionsRegion() {
    return <div ref={use(PageDock)?.setRegion} className="contents" />;
}

// Where a phone's header puts its actions: in the page's form's bar, or in a bar of their own when one is the page's
// main action. Without either they stay beside the title.
export function usePageDock(hasMain: boolean): ((actions: ReactNode) => ReactNode) | undefined {
    const dock = use(PageDock);
    const isPhone = useFoldsActions();
    const slot = isPhone ? dock?.slot : null;
    const region = isPhone ? dock?.region : null;
    const docks = isPhone && !!dock && (!!slot || hasMain);
    const hold = dock?.hold;
    useLayoutEffect(() => (docks ? hold?.() : undefined), [docks, hold]);
    if (slot) return (actions) => createPortal(actions, slot);
    if (!docks || !region) return undefined;
    return (actions) => createPortal(<PageActionsBar isDock>{actions}</PageActionsBar>, region);
}

// The same actions in a bar at the bottom of a phone's window, within the thumb's reach: at their own width once the
// title has scrolled away, or as a dock that is always there, whose main action fills it. A form's own bar, which holds
// the page's save, takes its place.
export function PageActionsBar({ isDock = false, children }: { isDock?: boolean; children: ReactNode }) {
    return (
        <div
            data-page-actions-bar=""
            className={cn(
                'fixed inset-x-0 bottom-0 z-20 flex flex-wrap items-center justify-end gap-2 border-t bg-background px-3 pt-2.5 pb-[calc(env(safe-area-inset-bottom)+(--spacing(2.5)))] empty:hidden [:root:has([data-sticky-action-bar])_&]:hidden',
                isDock
                    ? '[&_[data-toolbar-primary]]:flex-1 [&_[data-toolbar-primary]>*]:flex-1 [&>[role=group]]:grow [&>[role=group]]:basis-40'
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
            {beforeHeading}
            {/* The actions' share of the row is the same however many fit, since their toolbar measures it. */}
            <div className={cn(joins && 'flex min-w-0 flex-wrap items-center justify-between gap-x-6 gap-y-3')}>
                <div
                    className={cn(
                        'grid min-w-0 gap-x-4 gap-y-0.5 sm:gap-y-1',
                        actions &&
                            'grid-cols-[minmax(0,1fr)_fit-content(50%)] sm:grid-cols-[minmax(0,max-content)_minmax(min(var(--actions-width,30%),70%),1fr)]',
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
                            data-slot="page-actions"
                            className={cn(
                                'flex max-w-full min-w-0 items-center justify-end gap-2 flex-wrap empty:hidden sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:self-start [&>[role=group]]:min-w-0 [&>[role=group]]:flex-auto sm:[&>[role=group]]:basis-(--toolbar-width) [&>[role=group]]:justify-end',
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
            {afterHeading}
            {filters && !joins && <div className="min-w-0 pt-3">{filters}</div>}
        </div>
    );
}
