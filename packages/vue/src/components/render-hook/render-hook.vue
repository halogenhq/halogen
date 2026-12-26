<script setup lang="ts">
import { isAboveContent, renderHookClass, type RenderHook as Hook, type RenderHookComponent } from '@halogenhq/core';
import { usePage, WhenVisible } from '@inertiajs/vue3';
import { computed } from 'vue';
import HostComponent from '@/components/host-component.vue';
import { cn } from '@/lib/cn';
import { useRenderHook } from './hooks';

// The props that each visit computes for the user come with the page above its content, in `pageHookProps`. Any other
// component's are in the optional `renderHookProps`, which the page asks for once the component scrolls into view.
const { hook, recordKey } = defineProps<{
    hook: Hook;
    // The row's, in a hook of each row of a table.
    recordKey?: string;
}>();
const page = usePage<{ pageHookProps?: Record<string, unknown>; renderHookProps?: Record<string, unknown> | null }>();
const items = useRenderHook(hook);
const place = computed(() => renderHookClass(hook));

const isLazy = (item: RenderHookComponent) => item.propsKey != null && !isAboveContent(hook);
const propsOf = ({ props, propsKey }: RenderHookComponent) =>
    propsKey == null ? props : page.props[isAboveContent(hook) ? 'pageHookProps' : 'renderHookProps']?.[propsKey];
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
                <HostComponent
                    v-if="propsOf(item) !== undefined"
                    :name="item.component"
                    :props="bound(propsOf(item))"
                />
                <template #fallback />
            </WhenVisible>
            <HostComponent
                v-else-if="propsOf(item) !== undefined"
                :name="item.component"
                :props="bound(propsOf(item))"
            />
        </div>
    </div>
    <template v-for="(item, index) in items" v-else :key="`${item.component}-${index}`">
        <WhenVisible v-if="isLazy(item)" data="renderHookProps">
            <HostComponent v-if="propsOf(item) !== undefined" :name="item.component" :props="bound(propsOf(item))" />
            <template #fallback />
        </WhenVisible>
        <HostComponent v-else-if="propsOf(item) !== undefined" :name="item.component" :props="bound(propsOf(item))" />
    </template>
</template>
