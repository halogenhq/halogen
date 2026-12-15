import type { RenderHook as Hook, RenderHookComponent, RenderHookProps } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage, WhenVisible } from '@inertiajs/react';
import { memo } from 'react';
import { HostComponent } from '@/components/host-component';
import { usePanel } from '@/lib/panel-context';

type Props = { hook: Hook; recordKey?: string };

// Most places hold nothing, and leave the page unread.
export function RenderHook(props: Props) {
    const isPlaced = usePanel()?.renderHooks?.some((item) => item.hook === props.hook);
    return isPlaced ? <PlacedHook {...props} /> : null;
}

// A component whose props each visit computes for the user on the page waits for the optional shared prop
// `renderHookProps`, which the page asks for once the component scrolls into view.
function PlacedHook({ hook, recordKey }: Props) {
    const { renderHookProps } = usePage<{ renderHookProps?: Record<string, unknown> | null }>().props;
    return useRenderHook(hook).map((item, index) => {
        const key = `${item.component}-${index}`;
        if (item.propsKey == null)
            return <HookComponent key={key} name={item.component} props={item.props} recordKey={recordKey} />;
        const props = renderHookProps?.[item.propsKey];
        return (
            <WhenVisible key={key} data="renderHookProps" fallback={null}>
                {props !== undefined && <HookComponent name={item.component} props={props} recordKey={recordKey} />}
            </WhenVisible>
        );
    });
}

// `recordKey` is the row's, in a hook of each row of a table.
const HookComponent = memo(function HookComponent({ name, props, recordKey }: RenderHookProps & { name: string }) {
    return <HostComponent name={name} props={recordKey === undefined ? { props } : { props, recordKey }} />;
});

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): RenderHookComponent[] {
    return renderHooksOn(usePage()).filter((item) => item.hook === hook);
}

export function needsHeadingProps(item: RenderHookComponent) {
    return item.propsKey != null && (item.hook === 'pageHeaderHeadingBefore' || item.hook === 'pageHeaderHeadingAfter');
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel, resource } = page.props as {
        panel?: { renderHooks?: RenderHookComponent[] };
        resource?: { slug?: string };
    };
    return (panel?.renderHooks ?? []).filter((item) => isShown(item, page.component, resource?.slug));
}

// `resource` is the slug of the page's resource, if any.
function isShown(item: RenderHookComponent, component: string, resource: string | undefined): boolean {
    if (item.pages?.length && !item.pages.includes(component as NonNullable<RenderHookComponent['pages']>[number])) {
        return false;
    }
    return !item.resources?.length || (resource !== undefined && item.resources.includes(resource));
}
