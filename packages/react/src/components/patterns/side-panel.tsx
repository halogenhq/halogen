import { readJson, userStorageKey, writeJson } from '@halogenhq/core';
import { DialogContent } from '@ui-sdk/react/dialog';
import { XIcon } from 'lucide-react';
import {
    createContext,
    use,
    useCallback,
    useEffect,
    useId,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
    type CSSProperties,
    type Dispatch,
    type ReactNode,
    type RefObject,
    type SetStateAction,
} from 'react';
import { createPortal } from 'react-dom';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { Sheet, SheetClose, SheetContent, SheetDescription, SheetTitle } from '@/components/ui/sheet';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useCloseOnVisit } from '@/hooks/use-close-on-visit';
import { useCoversWindowBottom } from '@/hooks/use-covers-window-bottom';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { useDirection, useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';

// What the panel's header shows of its owner.
// On a phone, an `isSheet` owner rises from the bottom, with the page's bar above it, and any other fills the window.
type Heading = { title: string; description?: string; isSheet?: boolean };

type Opened = Heading & { id: string };

type Place = {
    opened: Opened | null;
    setOpened: Dispatch<SetStateAction<Opened | null>>;
    // Where the open panel draws its content.
    target: HTMLElement | null;
    setTarget: (target: HTMLElement | null) => void;
    // Where its owner draws its own buttons in the header, beside Close.
    tools: HTMLElement | null;
    setTools: (tools: HTMLElement | null) => void;
    // Whether a write that the owner sends keeps the panel over the page it lands on.
    heldRef: RefObject<boolean>;
};

const SidePanelContext = createContext<Place | null>(null);

// The handle that sizes a docked panel comes with the first panel that opens.
const SidePanelHandle = lazyExport(() => import('@/components/patterns/side-panel-handle'), 'SidePanelHandle');

// In pixels, until the user drags the panel to another width, which the browser keeps.
const WIDTH = 400;

// The place beside the page, at its end side, which the assistant and a record's discussion take one at a time. From
// the sidebar's breakpoint up it docks, and the page, which follows its container, takes the rest of the width. The
// page's element stays as it is as the panel opens and closes, so that nothing of the page mounts again. Below the
// breakpoint it lies over the page, and closes as the page behind it changes: a non-modal sheet at
// the end edge, or on a phone a modal one from the bottom, under the top bar's edge. It ends at the on-screen
// keyboard, which would otherwise cover what the panel holds at its foot. The panel lives in the persistent layout, so a
// docked one stays open from page to page while its owner does.
export function SidePanelProvider({ children }: { children: ReactNode }) {
    const [opened, setOpened] = useState<Opened | null>(null);
    const [target, setTarget] = useState<HTMLElement | null>(null);
    const [tools, setTools] = useState<HTMLElement | null>(null);
    const heldRef = useRef(false);
    const place = useMemo(
        () => ({ opened, setOpened, target, setTarget, tools, setTools, heldRef }),
        [opened, target, tools],
    );
    return <SidePanelContext value={place}>{children}</SidePanelContext>;
}

// Where the side panel docks beside `children`, the page.
export function SidePanelDock({ children }: { children: ReactNode }) {
    const t = useTranslator();
    const { opened, setOpened, setTarget, setTools, heldRef } = use(SidePanelContext)!;
    const { overPage } = useShellSidebar();
    const isOpen = opened !== null;
    const close = useCallback(() => setOpened(null), [setOpened]);
    const owner = { auth: useAuth(), panel: usePanel() };
    const widthKey = userStorageKey('side-panel-width', owner, owner.panel.path);
    const [width, setWidth] = useState(() => readJson<number>(widthKey) ?? WIDTH);
    const panelId = useId();
    const titleId = useId();
    const [docked, setDocked] = useState<HTMLElement | null>(null);
    const [sheet, setSheet] = useState<HTMLElement | null>(null);
    // A phone's sheet takes the whole window, so its toasts drop from the top instead.
    const phone = useIsBelow('sm');
    useToastInset(docked ?? (phone ? null : sheet), useDirection() === 'rtl');
    useCoversWindowBottom(overPage && isOpen);
    const heading = useRef<HTMLHeadingElement>(null);
    const openedId = opened?.id;
    // The focus goes to the panel as one opens, so that a screen reader reads where it is, and back to what opened it as
    // it closes, when the focus was in it.
    const opener = useRef<Element | null>(null);
    useEffect(() => {
        if (!openedId) return;
        opener.current = document.activeElement;
        heading.current?.focus();
        const region = heading.current?.closest('section, [data-halogen-sheet]');
        return () => {
            const focused = document.activeElement;
            if (focused === document.body || (focused && region?.contains(focused)) || !focused?.isConnected)
                (opener.current as HTMLElement | null)?.focus?.();
        };
    }, [openedId]);
    const leave = useCallback(() => {
        if (!heldRef.current) close();
    }, [heldRef, close]);
    useCloseOnVisit(overPage && isOpen, leave);

    const content = (dialog: boolean) => {
        if (!opened) return null;
        const Title = dialog ? SheetTitle : 'h2';
        const Description = dialog ? SheetDescription : 'p';
        const close = <XIcon aria-hidden="true" />;
        return (
            <>
                <div className="flex min-h-14 items-center gap-2 border-b py-2 ps-4 pe-3">
                    <div className="min-w-0 flex-1">
                        <Title
                            id={titleId}
                            ref={heading}
                            tabIndex={-1}
                            data-side-panel-title=""
                            className="text-base font-medium text-foreground outline-none"
                        >
                            {opened.title}
                        </Title>
                        {opened.description && (
                            <Description className="text-sm text-muted-foreground">{opened.description}</Description>
                        )}
                    </div>
                    <div ref={setTools} className="flex items-center gap-1 empty:hidden" />
                    {dialog ? (
                        <SheetClose render={<Button variant="ghost" size="icon-sm" aria-label={t('layout.close')} />}>
                            {close}
                        </SheetClose>
                    ) : (
                        <Button
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('layout.close')}
                            onClick={() => setOpened(null)}
                        >
                            {close}
                        </Button>
                    )}
                </div>
                <div ref={setTarget} className="flex min-h-0 flex-1 flex-col" />
            </>
        );
    };

    return (
        <>
            <div className="flex min-w-0 flex-1">
                {/* The page's column cuts what bleeds out of it, as the action bar's backdrop, at the docked panel. */}
                <div className="flex min-w-0 flex-1 flex-col overflow-x-clip">{children}</div>
                {!overPage && isOpen && (
                    <section
                        ref={setDocked}
                        id={panelId}
                        aria-labelledby={titleId}
                        style={{ width, blockSize: 'calc(100svh - var(--header-height))' }}
                        className="sticky top-(--header-height) flex max-w-1/2 shrink-0 flex-col self-start border-s bg-card text-sm text-card-foreground print:hidden"
                    >
                        <Suspense>
                            <SidePanelHandle
                                width={width}
                                panel={panelId}
                                onWidthChange={setWidth}
                                onWidthCommit={(next) => writeJson(widthKey, next)}
                            />
                        </Suspense>
                        {content(false)}
                    </section>
                )}
            </div>
            {overPage && isOpen && (
                <Sheet open modal={phone} closeOnOutsidePress={false} onOpenChange={(next) => !next && close()}>
                    {phone && opened.isSheet ? (
                        <SheetContent
                            side="bottom"
                            showCloseButton={false}
                            ref={setSheet}
                            initialFocus="[data-side-panel-title]"
                            data-halogen-sheet=""
                            className="top-12 gap-0 rounded-t-xl bg-card safe-area-pad pt-0 text-card-foreground data-[side=bottom]:bottom-(--keyboard-inset)"
                        >
                            {content(true)}
                        </SheetContent>
                    ) : (
                        // The registry's SheetContent always draws a backdrop, which would cover the page that a
                        // non-modal sheet leaves usable, so the sheet's content is UI SDK's, without one.
                        <DialogContent
                            ref={setSheet}
                            initialFocus="[data-side-panel-title]"
                            data-halogen-sheet=""
                            style={{ '--side-panel-width': `${width}px` } as CSSProperties}
                            className="fixed inset-0 bottom-(--keyboard-inset) flex flex-col bg-card safe-area-pad text-sm text-card-foreground shadow-lg sm:start-auto sm:w-(--side-panel-width) sm:max-w-1/2 sm:border-s sm:ps-0"
                        >
                            {content(true)}
                        </DialogContent>
                    )}
                </Sheet>
            )}
        </>
    );
}

// A toast at the window's end sits beside the panel rather than over its composer: `toast.css` moves the toasts' region
// by the room that the panel takes from that edge (`--side-panel-inset`).
function useToastInset(panel: HTMLElement | null, rtl: boolean) {
    useLayoutEffect(() => {
        if (!panel) return;
        const root = document.documentElement;
        const measure = () => {
            const { left, right } = panel.getBoundingClientRect();
            root.style.setProperty('--side-panel-inset', `${Math.max(0, rtl ? right : root.clientWidth - left)}px`);
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(panel);
        observer.observe(root);
        return () => {
            observer.disconnect();
            root.style.removeProperty('--side-panel-inset');
        };
    }, [panel, rtl]);
}

const NO_PLACE: Place = {
    opened: null,
    setOpened: () => {},
    target: null,
    setTarget: () => {},
    tools: null,
    setTools: () => {},
    heldRef: { current: false },
};

// The side panel of the owner `id`, headed by `heading`: whether it has the place, and what draws its content there,
// through a portal, so that the content keeps its owner's state and props. Opening it closes the other one. Outside the
// panel's layout, as in a test of one component, it stays closed.
export function useSidePanel(id: string, heading: Heading) {
    const { opened, setOpened, target, tools } = use(SidePanelContext) ?? NO_PLACE;
    const isOpen = opened?.id === id;
    const { title, description, isSheet } = heading;
    // The header follows its owner, such as a conversation that a first message titles.
    const changed = opened?.id === id && (opened.title !== title || opened.description !== description);
    useEffect(() => {
        if (changed) setOpened({ id, title, description, isSheet });
    }, [changed, id, title, description, isSheet, setOpened]);
    // A page that leaves takes its panel with it.
    useEffect(() => () => setOpened((current) => (current?.id === id ? null : current)), [id, setOpened]);
    return {
        isOpen,
        open: useCallback(
            () => setOpened({ id, title, description, isSheet }),
            [setOpened, id, title, description, isSheet],
        ),
        close: useCallback(() => setOpened(null), [setOpened]),
        // Whether the focus is in the open panel, its header included.
        hasFocus: useCallback(
            () => isOpen && !!target?.parentElement?.contains(document.activeElement),
            [isOpen, target],
        ),
        portal: (content: ReactNode) => (isOpen && target ? createPortal(content, target) : null),
        // Buttons of its own in the header, beside Close.
        tools: (content: ReactNode) => (isOpen && tools ? createPortal(content, tools) : null),
    };
}

// The callbacks of a write that starts in the panel, whose page shows behind it, so that the user goes on there.
export function useHeldSidePanel() {
    const { heldRef } = use(SidePanelContext) ?? NO_PLACE;
    return useMemo(
        () => ({ hold: () => void (heldRef.current = true), release: () => void (heldRef.current = false) }),
        [heldRef],
    );
}

// Whether the panel of the owner `id` has the place, for a control that opens it, such as a button in another bar, or
// any owner's without one.
export function useIsSidePanelOpen(id?: string): boolean {
    const { opened } = use(SidePanelContext) ?? NO_PLACE;
    return opened !== null && (id === undefined || opened.id === id);
}
