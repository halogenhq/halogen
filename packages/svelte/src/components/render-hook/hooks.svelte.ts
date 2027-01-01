import { renderHooksAt, type RenderHook, type RenderHookComponent } from '@halogenhq/core';
import { usePanel, usePlace } from '@/lib/panel-context.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: () => RenderHook): Current<RenderHookComponent[]> {
    const panel = usePanel();
    const place = usePlace();
    const items = $derived(
        renderHooksAt(panel.current?.renderHooks, place.current).filter((item) => item.hook === hook()),
    );
    return {
        get current() {
            return items;
        },
    };
}
