import * as icons from '@lucide/vue';
import { h, mergeProps, type Component, type VNodeChild } from 'vue';
import type { Draw } from './scenes';

const files = import.meta.glob<Record<string, Component>>('../src/components/ui/*/index.ts', { eager: true });
const parts = { ...icons, ...Object.assign({}, ...Object.values(files)) } as Record<string, Component>;

// A part takes its children as its default slot and what it draws itself as in its `render` slot.
export const drawVue: Draw<VNodeChild> = (type, given, ...children) => {
    const { as, ...props } = given ?? {};
    const part = parts[type];
    if (!part) return h(type, props, children);
    const slots = children.length > 0 ? { default: () => children } : {};
    if (!as) return h(part, props, slots);
    const [name, own] = as;
    return h(part, props, {
        ...slots,
        render: (scope: { props: Record<string, unknown>; children: Component }) =>
            parts[name]
                ? h(parts[name], mergeProps(scope.props, own ?? {}), () => h(scope.children))
                : h(name, mergeProps(scope.props, own ?? {}), h(scope.children)),
    });
};
