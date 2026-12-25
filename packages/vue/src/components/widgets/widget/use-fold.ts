import { readJson, WIDGETS_FOLD, writeJson } from '@halogenhq/core';
import { computed } from 'vue';
import { useIsBelow, type Breakpoint } from '@/lib/use-breakpoint';
import { useBrowserState } from '@/lib/use-hydrated';
import { useRememberedKey } from '@/lib/use-query-key';

// Open as the user last left it in this browser. Until then, it starts folded below a width of the window.
export function useFold(below: Breakpoint = 'sm') {
    const narrow = useIsBelow(below);
    const remembered = useRememberedKey(WIDGETS_FOLD);
    const chosen = useBrowserState<string | null>(
        () => null,
        () => (remembered.value ? readJson(remembered.value, 'text') : null),
    );
    const shown = computed(() => (chosen.value ? chosen.value === 'open' : !narrow.value));
    const toggle = () => {
        const next = shown.value ? 'collapsed' : 'open';
        chosen.value = next;
        if (remembered.value) writeJson(remembered.value, next, 'text');
    };
    return { shown, toggle };
}
