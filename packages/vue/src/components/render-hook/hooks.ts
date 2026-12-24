import { placeOf, renderHooksAt, type RenderHook as Hook, type RenderHookComponent } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { computed, type ComputedRef } from 'vue';
import { usePanel, usePlace } from '@/lib/panel-context';

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): ComputedRef<RenderHookComponent[]> {
    const panel = usePanel();
    const place = usePlace();
    return computed(() => renderHooksAt(panel.value?.renderHooks, place.value).filter((item) => item.hook === hook));
}

export function needsHeadingProps(item: RenderHookComponent) {
    return item.propsKey != null && (item.hook === 'pageHeaderHeadingBefore' || item.hook === 'pageHeaderHeadingAfter');
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}
