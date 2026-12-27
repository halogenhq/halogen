import { untrack } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

type Kind = 'rows' | 'branches' | 'cards';

// The tables, those of them with branches, and the boards on the page that the keyboard moves along, which the shortcut
// sheet lists the keys of.
const mounted = $state<Record<Kind, number>>({ rows: 0, branches: 0, cards: 0 });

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
