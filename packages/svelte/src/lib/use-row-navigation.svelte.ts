import { untrack } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

type Kind = 'rows' | 'links' | 'branches' | 'cells' | 'cards';

// The tables and the boards that the keyboard moves along, with the links that open their records, the tables with
// branches and the cells that the user types in, which the shortcut sheet lists the keys of.
const mounted = $state<Record<Kind, number>>({ rows: 0, links: 0, branches: 0, cells: 0, cards: 0 });

export function useHasNavigation(kind: Kind): Current<boolean> {
    return {
        get current() {
            return mounted[kind] > 0;
        },
    };
}

export function useNavigation(kind: Kind, isShown: () => boolean = () => true) {
    const shown = $derived(isShown());
    $effect(() => {
        if (!shown) return;
        untrack(() => mounted[kind]++);
        return () => void mounted[kind]--;
    });
}
