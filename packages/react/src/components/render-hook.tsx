import {
    placeOf,
    renderHooksAt,
    type RenderHook as Hook,
    type RenderHookComponent,
    type RenderHookProps,
} from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage, WhenVisible } from '@inertiajs/react';
import { memo } from 'react';
import { HostComponent } from '@/components/host-component';
import { usePanel, usePlace } from '@/lib/panel-context';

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
    const items = useRenderHook(hook).map((item, index) => {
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
    const apart = APART[hook];
    return apart
        ? items.map((item) => (
              <div key={item.key} className={apart}>
                  {item}
              </div>
          ))
        : items;
}

// The places whose neighbours leave no gap. A component that draws nothing takes no room.
const APART: Partial<Record<Hook, string>> = {
    pageHeaderHeadingBefore: 'has-[>:not(:empty)]:mb-2',
    pageHeaderHeadingAfter: 'has-[>:not(:empty)]:mt-2',
    subNavigationBefore: 'has-[>:not(:empty)]:mb-2',
    subNavigationAfter: 'has-[>:not(:empty)]:mt-2',
};

// `recordKey` is the row's, in a hook of each row of a table.
const HookComponent = memo(function HookComponent({ name, props, recordKey }: RenderHookProps & { name: string }) {
    return <HostComponent name={name} props={recordKey === undefined ? { props } : { props, recordKey }} />;
});

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): RenderHookComponent[] {
    const place = usePlace();
    return renderHooksAt(usePanel()?.renderHooks, place).filter((item) => item.hook === hook);
}

export function needsHeadingProps(item: RenderHookComponent) {
    return item.propsKey != null && (item.hook === 'pageHeaderHeadingBefore' || item.hook === 'pageHeaderHeadingAfter');
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}
