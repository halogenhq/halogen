import {
    computed,
    inject,
    nextTick,
    provide,
    shallowReactive,
    shallowRef,
    toValue,
    watch,
    watchPostEffect,
    type ComputedRef,
    type InjectionKey,
} from 'vue';
import type { MaybeRefOrGetter, ShallowRef } from 'vue';
import { useIsBelow } from '@/lib/use-breakpoint';

export const IN_PAGE_HEADER: InjectionKey<boolean> = Symbol('halogen-in-page-header');

const IN_ACTIONS_BAR: InjectionKey<boolean> = Symbol('halogen-in-actions-bar');

export const provideActionsBar = () => provide(IN_ACTIONS_BAR, true);

// Whether the header's actions show in the bar that follows a phone's scroll.
export const useIsInActionsBar = () => inject(IN_ACTIONS_BAR, false);

export type Dock = {
    // Where a form's bar takes the page's actions.
    slot: ShallowRef<HTMLElement | null>;
    // Where the page's main region holds a bar of the actions' own, so that a landmark holds it.
    region: ShallowRef<HTMLElement | null>;
    isDocked: Readonly<ShallowRef<boolean>>;
    // Marks the actions as docked until it is called back.
    hold: () => () => void;
};

export const PAGE_DOCK: InjectionKey<Dock> = Symbol('halogen-page-dock');

// Around the header and the page, which share a phone's bar.
export function providePageDock(): Dock {
    // Each holder adds itself in an effect, which would follow a count that it raises.
    const holds = shallowReactive(new Set<symbol>());
    const isDocked = shallowRef(false);
    // The actions that move between the header and the bar release their hold in the flush in which the others take
    // theirs, so it is read once the flush has ended, or the layout would render between the two and move them again.
    watch(
        () => holds.size > 0,
        () => void nextTick(() => (isDocked.value = holds.size > 0)),
    );
    const dock: Dock = {
        slot: shallowRef(null),
        region: shallowRef(null),
        isDocked,
        hold: () => {
            const holder = Symbol();
            holds.add(holder);
            return () => void holds.delete(holder);
        },
    };
    provide(PAGE_DOCK, dock);
    return dock;
}

// Where a phone's header puts its actions, and whether they get a bar of their own there.
export type DockPlace = { to: HTMLElement; hasBar: boolean };

// A page's own actions are a step larger than the controls of its lists and forms.
export function useIsPageHeader(): boolean {
    return inject(IN_PAGE_HEADER, false);
}

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): ComputedRef<boolean> {
    const isInHeader = useIsPageHeader();
    const isPhone = useIsBelow('sm');
    return computed(() => isPhone.value && isInHeader);
}

// Where a phone's header puts its actions, for `DockedActions`: in the page's form's bar, or in a bar of their own when
// one is the page's main action. Without either they stay beside the title.
export function usePageDock(hasMain: MaybeRefOrGetter<boolean>): ComputedRef<DockPlace | undefined> {
    const dock = inject(PAGE_DOCK, null);
    const isPhone = useFoldsActions();
    const docks = computed(() => isPhone.value && !!dock && (!!dock.slot.value || toValue(hasMain)));
    watchPostEffect((onCleanup) => {
        if (docks.value) onCleanup(dock!.hold());
    });
    return computed(() => {
        if (!docks.value) return undefined;
        if (dock!.slot.value) return { to: dock!.slot.value, hasBar: false };
        return dock!.region.value ? { to: dock!.region.value, hasBar: true } : undefined;
    });
}
