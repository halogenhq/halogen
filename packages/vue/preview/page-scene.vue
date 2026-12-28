<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed, type Component } from 'vue';
import { halogenPage } from '@/lib/panel-app';
import type { PageLayout } from '@/types';

// The page that Inertia renders as `component`, in its layout, with the props of the scene's page.
const { component } = defineProps<{ component: string }>();
const page = usePage();
const drawn = (await halogenPage(component)) as Component & { layout: (props: unknown) => PageLayout };
const layout = computed(() => drawn.layout(page.props));
</script>

<template>
    <component :is="layout[0]" v-bind="layout[1]">
        <component :is="drawn" v-bind="page.props" />
    </component>
</template>
