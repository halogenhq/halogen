import { getContext, setContext } from 'svelte';

export type SidebarContext = {
    readonly state: 'expanded' | 'collapsed';
    readonly open: boolean;
    setOpen: (open: boolean) => void;
    readonly openMobile: boolean;
    setOpenMobile: (open: boolean) => void;
    readonly isMobile: boolean;
    toggleSidebar: () => void;
};

const key = Symbol('sidebar');

export const setSidebar = (context: SidebarContext) => setContext(key, context);

export function useSidebar(): SidebarContext {
    const context = getContext<SidebarContext | undefined>(key);
    if (!context) {
        throw new Error('useSidebar must be used within a SidebarProvider.');
    }

    return context;
}
