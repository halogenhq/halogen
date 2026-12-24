import { readJson, writeJson } from '@halogenhq/core';
import { useIsBelow } from '@/lib/use-breakpoint.svelte';
import { useBrowserState } from '@/lib/use-hydrated.svelte';
import { useRememberedKey } from '@/lib/use-query-key.svelte';

// Open as the user last left it in this browser. Until then, a phone starts folded.
export function useFold() {
    const phone = useIsBelow(() => 'sm');
    const remembered = useRememberedKey('header-widgets');
    const chosen = useBrowserState<string | null>(
        () => null,
        () => (remembered.current ? readJson(remembered.current, 'text') : null),
    );
    const shown = $derived(chosen.current ? chosen.current === 'open' : !phone.current);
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
