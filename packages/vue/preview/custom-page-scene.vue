<script setup lang="ts">
import type { CustomPageScene } from '@halogenhq/conformance/scene';
import type { HalogenLayoutDetail } from '@halogenhq/core';
import { computed, h, shallowRef } from 'vue';
import PageHeaderActions from '@/components/actions/page-header-actions.vue';
import HostElement from '@/components/host-element.vue';
import PartSuspense from '@/components/suspense.vue';
import AppLayout from '@/layouts/app-layout.vue';
import { allowed } from './scene-page';

// The page takes its title from the element's `halogen-layout`.
const { page } = defineProps<{ page: CustomPageScene['page'] }>();
const asked = shallowRef<HalogenLayoutDetail>();
const layout = computed(() => {
    const { title, maxContentWidth, headerActions } = page.props;
    const actions = headerActions.length
        ? h(PageHeaderActions, { actions: headerActions, states: allowed(headerActions) })
        : undefined;
    return { title, maxContentWidth, actions, ...asked.value };
});
const props = computed(() => {
    const { title, maxContentWidth, props } = page.props;
    return { title, maxContentWidth, props };
});
</script>

<template>
    <AppLayout v-bind="layout">
        <PartSuspense>
            <HostElement
                :name="page.component"
                :props="props"
                :on-layout="(detail) => (asked = { ...asked, ...detail })"
            />
        </PartSuspense>
    </AppLayout>
</template>
