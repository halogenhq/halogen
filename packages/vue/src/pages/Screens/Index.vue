<script setup lang="ts">
import { translator, type ScreensIndexProps, type SharedProps } from '@halogenhq/core';
import { LayoutDashboardIcon } from '@lucide/vue';
import { computed } from 'vue';
import EmptyState from '@/components/patterns/empty-state.vue';
import SavedScreens from '@/components/saved-screens.vue';
import AppLayout from '@/layouts/app-layout.vue';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

// The user's screens, then those that others share, as the server orders them.
defineOptions({
    layout: (props: SharedProps): PageLayout => [AppLayout, { title: translator(props)('screens.title') }],
});
const { screens } = defineProps<ScreensIndexProps>();
const t = useTranslator();
const own = computed(() => screens.filter((screen) => screen.isOwn));
const others = computed(() => screens.filter((screen) => !screen.isOwn));
</script>

<template>
    <EmptyState v-if="screens.length === 0" :title="t('screens.empty')" :description="t('screens.empty_description')">
        <template #icon><LayoutDashboardIcon aria-hidden="true" /></template>
    </EmptyState>
    <div v-else class="flex flex-col gap-3 sm:gap-5">
        <SavedScreens v-if="own.length > 0" :screens="own" />
        <section v-if="others.length > 0" aria-labelledby="halogen-shared-screens" class="flex flex-col gap-3">
            <h2 id="halogen-shared-screens" class="text-base font-medium">{{ t('screens.shared_with_you') }}</h2>
            <SavedScreens :screens="others" />
        </section>
    </div>
</template>
