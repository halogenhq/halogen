import { h, type VNode } from 'vue';
import PartSuspense from '@/components/suspense.vue';

// A lazy part among the nodes that a page gives the layout, with `fallback` in its place until its code has loaded.
export function suspended(part: () => VNode, fallback?: () => VNode, key?: string): VNode {
    return h(PartSuspense, { key }, fallback ? { default: part, fallback } : { default: part });
}
