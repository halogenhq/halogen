import type { RenderHook as Hook } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { HostComponent } from '@/components/host-component';

/**
 * The components of the asset modules that render in `hook` (`Panel::render_hook`), in order, each with its `props`.
 * Nothing when the hook renders none.
 */
export function RenderHook({ hook }: { hook: Hook }) {
    const { panel } = usePage().props;
    const items = (panel.renderHooks ?? []).filter((item) => item.hook === hook);
    return items.map((item, index) => (
        <HostComponent key={`${item.component}-${index}`} name={item.component} props={{ props: item.props }} />
    ));
}
