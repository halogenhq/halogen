import { useCallback, useState, type ComponentProps } from 'react';
import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { usePanel } from '@/lib/panel-context';

// Below `xl` the page would keep less than 480 px between the open sidebar and a docked side panel, so the sidebar
// collapses while the panel is open, and comes back as the user left it once the panel closes. Opening it meanwhile is
// the user's choice, which stands.
export function ShellSidebarProvider(props: ComponentProps<typeof SidebarProvider>) {
    const { sidebar } = usePanel();
    const [isChosenOpen, setChosenOpen] = useState(!sidebar?.isCollapsed);
    const isCrowded = useIsBelow('xl');
    const isPanelOpen = useIsSidePanelOpen();
    const [isKept, setKept] = useState(false);
    if (isKept && !isPanelOpen) setKept(false);
    const yields = isPanelOpen && isCrowded && !isKept && sidebar?.collapsible !== 'none';
    const choose = useCallback(
        (open: boolean) => {
            setChosenOpen(open);
            setKept(isPanelOpen);
        },
        [isPanelOpen],
    );
    return <SidebarProvider open={isChosenOpen && !yields} onOpenChange={choose} {...props} />;
}
