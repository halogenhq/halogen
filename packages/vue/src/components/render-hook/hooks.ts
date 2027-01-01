import { renderHooksAt, type RenderHook as Hook, type RenderHookComponent } from '@halogenhq/core';
import { computed, type ComputedRef } from 'vue';
import { usePanel, usePlace } from '@/lib/panel-context';

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): ComputedRef<RenderHookComponent[]> {
    const panel = usePanel();
    const place = usePlace();
    return computed(() => renderHooksAt(panel.value?.renderHooks, place.value).filter((item) => item.hook === hook));
}
