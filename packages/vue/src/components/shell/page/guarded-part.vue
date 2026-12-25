<script setup lang="ts">
import { cloneVNode, isVNode, type VNode } from 'vue';
import ErrorBoundary from '@/components/error-boundary.vue';
import PartFailed from '@/components/part-failed.vue';

// What a page gives the layout, which goes on when the part fails as it draws.
const { part, resetKey } = defineProps<{ part: VNode; resetKey: string }>();

// Vue keeps the nodes that it draws in their parent's array of children, which a clone shares. A page's actions move
// between the header and the bar, where one would take the other's nodes away, so each place draws children of its own.
function own(node: VNode): VNode {
    const copy = cloneVNode(node);
    if (Array.isArray(node.children)) {
        copy.children = node.children.map((child) => (isVNode(child) ? own(child) : child));
    }
    return copy;
}
</script>

<template>
    <ErrorBoundary :reset-key="resetKey">
        <component :is="own(part)" />
        <template #fallback="{ retry }"><PartFailed @retry="retry" /></template>
    </ErrorBoundary>
</template>
