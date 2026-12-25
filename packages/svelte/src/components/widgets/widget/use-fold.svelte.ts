import { readJson, WIDGETS_FOLD, writeJson } from '@halogenhq/core';
import { useIsBelow, type Breakpoint } from '@/lib/use-breakpoint.svelte';
import { useBrowserState } from '@/lib/use-hydrated.svelte';
import { useRememberedKey } from '@/lib/use-query-key.svelte';

// Open as the user last left it in this browser. Until then, it starts folded below a width of the window.
export function useFold(below: Breakpoint = 'sm') {
    const narrow = useIsBelow(() => below);
    const remembered = useRememberedKey(WIDGETS_FOLD);
    const chosen = useBrowserState<string | null>(
        () => null,
        () => (remembered.current ? readJson(remembered.current, 'text') : null),
    );
    const shown = $derived(chosen.current ? chosen.current === 'open' : !narrow.current);
    const toggle = () => {
        const next = shown ? 'collapsed' : 'open';
        chosen.current = next;
        if (remembered.current) writeJson(remembered.current, next, 'text');
    };
    return {
        get shown() {
            return shown;
        },
        toggle,
    };
}
