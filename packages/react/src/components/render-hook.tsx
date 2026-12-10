import type { RenderHook as Hook, RenderHookComponent } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage, WhenVisible } from '@inertiajs/react';
import { HostComponent } from '@/components/host-component';

/**
 * The components of the asset modules that render in `hook` (`Panel::render_hook`) on the page shown, in order, each
 * with its `props`: those scoped to resources render on those resources' pages alone, and those scoped to pages on
 * those pages alone. A component whose props each visit computes for the user waits for the optional shared prop
 * `renderHookProps`, which the page asks for once the component scrolls into view. Nothing when the hook renders none.
 */
export function RenderHook({ hook }: { hook: Hook }) {
    const { renderHookProps } = usePage<{ renderHookProps?: Record<string, unknown> | null }>().props;
    return useRenderHook(hook).map((item, index) => {
        const key = `${item.component}-${index}`;
        if (item.propsKey == null)
            return <HostComponent key={key} name={item.component} props={{ props: item.props }} />;
        const props = renderHookProps?.[item.propsKey];
        return (
            <WhenVisible key={key} data="renderHookProps" fallback={null}>
                {props !== undefined && <HostComponent name={item.component} props={{ props }} />}
            </WhenVisible>
        );
    });
}

/** The components that render in `hook` on the page shown, which a layout asks for to leave out an empty place. */
export function useRenderHook(hook: Hook): RenderHookComponent[] {
    return renderHooksOn(usePage()).filter((item) => item.hook === hook);
}

/** The components that render in any hook on `page`. */
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel, resource } = page.props as {
        panel?: { renderHooks?: RenderHookComponent[] };
        resource?: { slug?: string };
    };
    return (panel?.renderHooks ?? []).filter((item) => isShown(item, page.component, resource?.slug));
}

/** Whether `item` renders on the page `component`, of the resource whose slug is `resource`, if any. */
function isShown(item: RenderHookComponent, component: string, resource: string | undefined): boolean {
    if (item.pages?.length && !item.pages.includes(component as NonNullable<RenderHookComponent['pages']>[number])) {
        return false;
    }
    return !item.resources?.length || (resource !== undefined && item.resources.includes(resource));
}
