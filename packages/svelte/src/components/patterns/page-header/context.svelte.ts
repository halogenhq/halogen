import { getContext, tick, untrack } from 'svelte';
import { useIsBelow } from '@/lib/use-breakpoint.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

export const IN_PAGE_HEADER = Symbol('halogen-in-page-header');
export const IN_ACTIONS_BAR = Symbol('halogen-in-actions-bar');
export const PAGE_DOCK = Symbol('halogen-page-dock');

// What the header and the page of a phone's bar share.
export class Dock {
    // Where a form's bar takes the page's actions.
    slot = $state.raw<HTMLElement | null>(null);
    // Where the page's main region holds a bar of the actions' own, so that a landmark holds it.
    region = $state.raw<HTMLElement | null>(null);
    #holds = $state(0);

    get isDocked() {
        return this.#holds > 0;
    }

    // Marks the actions as docked until it is called back, which waits for the actions that move to hold it from their next
    // place. Otherwise the layout would move them back, and never settle.
    hold() {
        untrack(() => (this.#holds += 1));
        return () => void tick().then(() => (this.#holds -= 1));
    }
}

export const useDock = () => getContext<Dock | undefined>(PAGE_DOCK);

// Where a phone's header puts its actions, and whether they get a bar of their own there.
export type DockPlace = { to: HTMLElement; hasBar: boolean };

// A page's own actions are a step larger than the controls of its lists and forms.
export function useIsPageHeader(): boolean {
    return getContext<boolean | undefined>(IN_PAGE_HEADER) ?? false;
}

// Whether the header's actions show in the bar that follows a phone's scroll.
export function useIsInActionsBar(): boolean {
    return getContext<boolean | undefined>(IN_ACTIONS_BAR) ?? false;
}

// On a phone the header's actions sit on the title's line, where only the main one has the room for its label.
export function useFoldsActions(): Current<boolean> {
    const isInHeader = useIsPageHeader();
    const isPhone = useIsBelow(() => 'sm');
    return {
        get current() {
            return isPhone.current && isInHeader;
        },
    };
}

// Whether the header's actions have taken their place in a phone's bar, so that the layout moves none as it scrolls.
export function useIsDocked(): Current<boolean> {
    const dock = useDock();
    return {
        get current() {
            return dock?.isDocked ?? false;
        },
    };
}

// Where a phone's header puts its actions, for `DockedActions`: in the page's form's bar, or in a bar of their own when
// one is the page's main action. Without either they stay beside the title.
export function usePageDock(hasMain: () => boolean): Current<DockPlace | undefined> {
    const dock = useDock();
    const isPhone = useFoldsActions();
    const docks = $derived(isPhone.current && !!dock && (!!dock.slot || hasMain()));
    $effect(() => {
        if (docks) return dock!.hold();
    });
    const place = $derived.by((): DockPlace | undefined => {
        if (!docks) return undefined;
        if (dock!.slot) return { to: dock!.slot, hasBar: false };
        return dock!.region ? { to: dock!.region, hasBar: true } : undefined;
    });
    return {
        get current() {
            return place;
        },
    };
}
