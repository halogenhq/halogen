<script setup lang="ts">
import { isMember } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, type Component } from 'vue';
import AppLayout from '@/layouts/app-layout.vue';
import { halogenPage } from '@/lib/panel-app';
import type { LayoutProps, PageLayout } from '@/types';

// The page that Inertia renders as `component`, in its layout, with the props of the scene's page.
const { component } = defineProps<{ component: string }>();
const page = usePage();
const drawn = (await halogenPage(component)) as Component & { layout: (props: unknown) => PageLayout | LayoutProps };
// The error page of a guest has no layout, and a member's the panel's.
const layout = computed(() => {
    const given = drawn.layout(page.props);
    if (Array.isArray(given)) return given;
    return isMember(page.props) ? ([AppLayout, given] as const) : null;
});
</script>

<template>
    <component :is="drawn" v-if="!layout" v-bind="page.props" />
    <component :is="layout[0]" v-else v-bind="layout[1]">
        <component :is="drawn" v-bind="page.props" />
    </component>
</template>
