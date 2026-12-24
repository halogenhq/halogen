import { placeOf, renderHooksAt, type RenderHook, type RenderHookComponent } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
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

export function needsHeadingProps(item: RenderHookComponent) {
    return item.propsKey != null && (item.hook === 'pageHeaderHeadingBefore' || item.hook === 'pageHeaderHeadingAfter');
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}
