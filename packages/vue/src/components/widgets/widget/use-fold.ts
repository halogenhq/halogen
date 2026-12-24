import { readJson, writeJson } from '@halogenhq/core';
import { computed } from 'vue';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useBrowserState } from '@/lib/use-hydrated';
import { useRememberedKey } from '@/lib/use-query-key';

// Open as the user last left it in this browser. Until then, a phone starts folded.
export function useFold() {
    const phone = useIsBelow('sm');
    const remembered = useRememberedKey('header-widgets');
    const chosen = useBrowserState<string | null>(
        () => null,
        () => (remembered.value ? readJson(remembered.value, 'text') : null),
    );
    const shown = computed(() => (chosen.value ? chosen.value === 'open' : !phone.value));
    const toggle = () => {
        const next = shown.value ? 'collapsed' : 'open';
        chosen.value = next;
        if (remembered.value) writeJson(remembered.value, next, 'text');
    };
    return { shown, toggle };
}
