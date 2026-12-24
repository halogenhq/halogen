<script setup lang="ts">
import type { ResourcePageScene } from '@halogenhq/conformance/scene';
import { usePage } from '@inertiajs/vue3';
import { computed, type Component } from 'vue';
import DashboardPage from '@/pages/Dashboard.vue';
import Create from '@/pages/Resources/Create.vue';
import Edit from '@/pages/Resources/Edit.vue';
import Index from '@/pages/Resources/Index.vue';
import View from '@/pages/Resources/View.vue';
import type { PageLayout } from '@/types';

type Page = Component & { layout: (props: unknown) => PageLayout };

// The dashboard without a resource's page.
const { resourcePage } = defineProps<{ resourcePage?: ResourcePageScene['resourcePage'] }>();
const page = usePage();
const drawn = computed(
    () =>
        (resourcePage
            ? { index: Index, create: Create, edit: Edit, view: View }[resourcePage]
            : DashboardPage) as unknown as Page,
);
const layout = computed(() => drawn.value.layout(page.props));
</script>

<template>
    <component :is="layout[0]" v-bind="layout[1]">
        <component :is="drawn" v-bind="page.props" />
    </component>
</template>
