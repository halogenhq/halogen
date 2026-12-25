<script setup lang="ts">
import { renderHookClass, type RenderHook as Hook, type RenderHookComponent } from '@halogenhq/core';
import { usePage, WhenVisible } from '@inertiajs/vue3';
import { computed } from 'vue';
import HostComponent from '@/components/host-component.vue';
import { cn } from '@/lib/cn';
import { useRenderHook } from './hooks';

// A component whose props each visit computes for the user on the page waits for the optional shared prop
// `renderHookProps`, which the page asks for once the component scrolls into view.
const { hook, recordKey } = defineProps<{
    hook: Hook;
    // The row's, in a hook of each row of a table.
    recordKey?: string;
}>();
const page = usePage<{ renderHookProps?: Record<string, unknown> | null }>();
const items = useRenderHook(hook);
const place = computed(() => renderHookClass(hook));

const isLazy = (item: RenderHookComponent) => item.propsKey != null;
const loaded = (item: RenderHookComponent) => page.props.renderHookProps?.[item.propsKey!];
const bound = (props: unknown) => (recordKey === undefined ? { props } : { props, recordKey });
</script>

<template>
    <div
        v-if="items.length > 0 && place !== null"
        data-slot="render-hook"
        :class="cn('not-has-[>:not(:empty)]:hidden', place)"
    >
        <!-- A block of its own, so that the column's gap applies and a button in it keeps its width. -->
        <div v-for="(item, index) in items" :key="`${item.component}-${index}`" class="min-w-0 empty:hidden">
            <WhenVisible v-if="isLazy(item)" data="renderHookProps">
                <HostComponent v-if="loaded(item) !== undefined" :name="item.component" :props="bound(loaded(item))" />
                <template #fallback />
            </WhenVisible>
            <HostComponent v-else :name="item.component" :props="bound(item.props)" />
        </div>
    </div>
    <template v-for="(item, index) in items" v-else :key="`${item.component}-${index}`">
        <WhenVisible v-if="isLazy(item)" data="renderHookProps">
            <HostComponent v-if="loaded(item) !== undefined" :name="item.component" :props="bound(loaded(item))" />
            <template #fallback />
        </WhenVisible>
        <HostComponent v-else :name="item.component" :props="bound(item.props)" />
    </template>
</template>
