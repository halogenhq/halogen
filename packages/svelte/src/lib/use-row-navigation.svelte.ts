import { onMount } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

type Kind = 'rows' | 'cards';

// The tables and the boards on the page that the keyboard moves along, which the shortcut sheet lists the keys of.
const mounted = $state<Record<Kind, number>>({ rows: 0, cards: 0 });

export function useHasNavigation(kind: Kind): Current<boolean> {
    return {
        get current() {
            return mounted[kind] > 0;
        },
    };
}

export function useNavigation(kind: Kind) {
    onMount(() => {
        mounted[kind]++;
        return () => void mounted[kind]--;
    });
}
