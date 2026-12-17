import { userStorageKey } from '@halogenhq/core';
import { DialogContent } from '@ui-sdk/react/dialog';
import { createResizableController, Resizable, ResizableHandle, ResizablePanel } from '@ui-sdk/react/resizable';
import { XIcon } from 'lucide-react';
import {
    createContext,
    use,
    useCallback,
    useEffect,
    useId,
    useMemo,
    useRef,
    useState,
    type Dispatch,
    type ReactNode,
    type SetStateAction,
} from 'react';
import { createPortal } from 'react-dom';
import { Button } from '@/components/ui/button';
import { Sheet, SheetClose, SheetDescription, SheetTitle } from '@/components/ui/sheet';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// What the panel's header shows of its owner.
type Heading = { title: string; description?: string };

type Opened = Heading & { id: string };

type Place = {
    opened: Opened | null;
    setOpened: Dispatch<SetStateAction<Opened | null>>;
    // Where the open panel draws its content.
    target: HTMLElement | null;
};

const SidePanelContext = createContext<Place | null>(null);

const SIDE = 'side-panel';

// The place beside the page, at its end side, which the assistant and a record's discussion take one at a time. From
// the sidebar's breakpoint up it docks, and the page, which follows its container, takes the rest of the width, which
// the user drags and the browser keeps. Closed, it is a panel collapsed to nothing, so that the page's tree stays as it
// is as the panel opens and closes. Below the breakpoint it covers the page, without a backdrop, so that it stays a
// non-modal dialog. The panel lives in the persistent layout, so it stays open from page to page while its owner does.
export function SidePanel({ children }: { children: ReactNode }) {
    const t = useTranslator();
    const [opened, setOpened] = useState<Opened | null>(null);
    const [target, setTarget] = useState<HTMLElement | null>(null);
    const place = useMemo(() => ({ opened, setOpened, target }), [opened, target]);
    const { overPage } = useShellSidebar();
    const owner = { auth: useAuth(), panel: usePanel() };
    const controller = useMemo(() => createResizableController(), []);
    const isOpen = opened !== null;
    useEffect(() => {
        if (overPage) return;
        if (isOpen) controller.expand(SIDE);
        else controller.collapse(SIDE);
    }, [controller, isOpen, overPage]);
    const close = () => setOpened(null);
    const titleId = useId();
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

    const content = (dialog: boolean) => {
        if (!opened) return null;
        const Title = dialog ? SheetTitle : 'h2';
        const Description = dialog ? SheetDescription : 'p';
        const close = <XIcon aria-hidden="true" />;
        return (
            <>
                <div className="flex items-start gap-2 border-b p-4">
                    <div className="min-w-0 flex-1">
                        <Title
                            id={titleId}
                            ref={heading}
                            tabIndex={-1}
                            className="text-base font-medium text-foreground outline-none"
                        >
                            {opened.title}
                        </Title>
                        {opened.description && (
                            <Description className="text-sm text-muted-foreground">{opened.description}</Description>
                        )}
                    </div>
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
        <SidePanelContext value={place}>
            {overPage ? (
                children
            ) : (
                <Resizable
                    controller={controller}
                    autoSaveId={userStorageKey('side-panel', owner, owner.panel.path)}
                    className="flex min-w-0 flex-1"
                >
                    <ResizablePanel id="page" minSize="24rem" className="flex min-w-0 flex-col">
                        {children}
                    </ResizablePanel>
                    <ResizableHandle disabled={!isOpen} className="w-px bg-border data-disabled:hidden" />
                    <ResizablePanel
                        id={SIDE}
                        defaultSize={0}
                        minSize="24rem"
                        maxSize="50%"
                        collapsible
                        className="sticky top-topbar flex h-[calc(100svh-var(--topbar-height))] flex-col self-start bg-popover text-sm text-popover-foreground"
                    >
                        {isOpen && (
                            <section aria-labelledby={titleId} className="flex min-h-0 flex-1 flex-col">
                                {content(false)}
                            </section>
                        )}
                    </ResizablePanel>
                </Resizable>
            )}
            {overPage && isOpen && (
                <Sheet open modal={false} onOpenChange={(next) => !next && close()}>
                    {/*
                      The registry's SheetContent always draws a backdrop, which would cover the page that a non-modal
                      sheet leaves usable, so the sheet's content is UI SDK's, without one, as its non-modal dialog is
                      documented.
                    */}
                    <DialogContent
                        data-halogen-sheet=""
                        className="fixed inset-0 flex flex-col bg-popover text-sm text-popover-foreground shadow-lg"
                    >
                        {content(true)}
                    </DialogContent>
                </Sheet>
            )}
        </SidePanelContext>
    );
}

const NO_PLACE: Place = { opened: null, setOpened: () => {}, target: null };

// The side panel of the owner `id`, headed by `heading`: whether it has the place, and what draws its content there,
// through a portal, so that the content keeps its owner's state and props. Opening it closes the other one. Outside the
// panel's layout, as in a test of one component, it stays closed.
export function useSidePanel(id: string, heading: Heading) {
    const { opened, setOpened, target } = use(SidePanelContext) ?? NO_PLACE;
    const isOpen = opened?.id === id;
    const { title, description } = heading;
    // The header follows its owner, such as a conversation that a first message titles.
    const changed = opened?.id === id && (opened.title !== title || opened.description !== description);
    useEffect(() => {
        if (changed) setOpened({ id, title, description });
    }, [changed, id, title, description, setOpened]);
    // A page that leaves takes its panel with it.
    useEffect(() => () => setOpened((current) => (current?.id === id ? null : current)), [id, setOpened]);
    return {
        isOpen,
        open: useCallback(() => setOpened({ id, title, description }), [setOpened, id, title, description]),
        close: useCallback(() => setOpened(null), [setOpened]),
        portal: (content: ReactNode) => (isOpen && target ? createPortal(content, target) : null),
    };
}
