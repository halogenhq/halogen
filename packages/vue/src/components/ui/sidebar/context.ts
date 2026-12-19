import { inject, type InjectionKey, type Ref } from 'vue';

export type SidebarContext = {
    state: Readonly<Ref<'expanded' | 'collapsed'>>;
    open: Readonly<Ref<boolean>>;
    setOpen: (open: boolean) => void;
    openMobile: Readonly<Ref<boolean>>;
    setOpenMobile: (open: boolean) => void;
    isMobile: Readonly<Ref<boolean>>;
    toggleSidebar: () => void;
};

export const SIDEBAR_CONTEXT: InjectionKey<SidebarContext> = Symbol('sidebar');

export function useSidebar(): SidebarContext {
    const context = inject(SIDEBAR_CONTEXT, null);
    if (!context) {
        throw new Error('useSidebar must be used within a SidebarProvider.');
    }

    return context;
}
