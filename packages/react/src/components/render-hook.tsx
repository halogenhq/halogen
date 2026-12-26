import {
    isAboveContent,
    placeOf,
    renderHookClass,
    renderHooksAt,
    type RenderHook as Hook,
    type RenderHookComponent,
    type RenderHookProps,
} from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage, WhenVisible } from '@inertiajs/react';
import { Fragment, memo } from 'react';
import { HostComponent } from '@/components/host-component';
import { cn } from '@/lib/cn';
import { usePanel, usePlace } from '@/lib/panel-context';

type Props = { hook: Hook; recordKey?: string };

type HookProps = { pageHookProps?: Record<string, unknown>; renderHookProps?: Record<string, unknown> | null };

// Most places hold nothing, and leave the page unread.
export function RenderHook(props: Props) {
    const isPlaced = usePanel()?.renderHooks?.some((item) => item.hook === props.hook);
    return isPlaced ? <PlacedHook {...props} /> : null;
}

// The props that each visit computes for the user come with the page above its content, in `pageHookProps`. Any other
// component's are in the optional `renderHookProps`, which the page asks for once the component scrolls into view.
function PlacedHook({ hook, recordKey }: Props) {
    const { pageHookProps, renderHookProps } = usePage<HookProps>().props;
    const computed = isAboveContent(hook) ? pageHookProps : renderHookProps;
    const items = useRenderHook(hook).map((item, index) => {
        const key = `${item.component}-${index}`;
        const props = item.propsKey == null ? item.props : computed?.[item.propsKey];
        const component = props !== undefined && (
            <HookComponent name={item.component} props={props} recordKey={recordKey} />
        );
        return item.propsKey == null || isAboveContent(hook) ? (
            <Fragment key={key}>{component}</Fragment>
        ) : (
            <WhenVisible key={key} data="renderHookProps" fallback={null}>
                {component}
            </WhenVisible>
        );
    });
    const place = renderHookClass(hook);
    if (items.length === 0 || place === null) return items;
    return (
        <div data-slot="render-hook" className={cn('not-has-[>:not(:empty)]:hidden', place)}>
            {items.map((item) => (
                // A block of its own, so that the column's gap applies and a button in it keeps its width.
                <div key={item.key} className="min-w-0 empty:hidden">
                    {item}
                </div>
            ))}
        </div>
    );
}

// `recordKey` is the row's, in a hook of each row of a table.
const HookComponent = memo(function HookComponent({ name, props, recordKey }: RenderHookProps & { name: string }) {
    return <HostComponent name={name} props={recordKey === undefined ? { props } : { props, recordKey }} />;
});

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): RenderHookComponent[] {
    const place = usePlace();
    return renderHooksAt(usePanel()?.renderHooks, place).filter((item) => item.hook === hook);
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}
