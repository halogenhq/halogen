<script setup lang="ts">
import type { ScreensShowProps, SharedProps } from '@halogenhq/core';
import { h } from 'vue';
import ScreenActions from '@/components/screens/screen-actions.vue';
import ScreenView from '@/components/screens/screen-view.vue';
import SharedScreenDescription from '@/components/shared-screen-description.vue';
import AppLayout from '@/layouts/app-layout.vue';
import type { PageLayout } from '@/types';

type Props = ScreensShowProps;

// A saved screen, or one of a conversation that nobody saved, resolved for the viewer.
defineOptions({
    layout: ({ view, saved, source }: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: view.title,
            description:
                saved && !saved.isOwn
                    ? h(SharedScreenDescription, { description: view.description, saved })
                    : view.description,
            actions: h(ScreenActions, { saved, source }),
        },
    ],
});
const { view } = defineProps<Props>();
</script>

<template><ScreenView :view="view" place="page" /></template>
