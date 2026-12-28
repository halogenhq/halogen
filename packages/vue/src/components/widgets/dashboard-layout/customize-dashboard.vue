<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const LayoutTools = lazyPart(chunks.layoutTools);
</script>

<script setup lang="ts">
import type { Dashboard } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { CheckIcon, LayoutDashboardIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { useIsInActionsBar, useIsPageHeader } from '@/components/patterns/page-header';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';
import { useIsCustomizing } from '@/lib/use-customizing';

// One button starts and ends it, so that it keeps the focus. The code of what it shows starts loading as the pointer or
// the focus reaches it.
const { dashboard } = defineProps<{ dashboard: Dashboard }>();
const t = useTranslator();
const customizing = useIsCustomizing(() => dashboard.url);
const size = useIsPageHeader() ? 'lg' : 'default';
// The bar would hold nothing else on most dashboards, and only what goes on needs to be at hand.
const isInBar = useIsInActionsBar();
const load = () => {
    void chunks.layoutTools();
    void chunks.customizedWidgets();
};
</script>

<template>
    <div
        v-if="customizing || !isInBar"
        :data-customizing="customizing ? '' : undefined"
        class="flex items-center gap-2 print:hidden"
    >
        <PartSuspense v-if="customizing"><LayoutTools :dashboard="dashboard" :size="size" /></PartSuspense>
        <!-- The icon alone beside a phone's title. -->
        <Button
            :variant="customizing ? 'default' : 'outline'"
            :size="size"
            data-customize-dashboard=""
            class="max-sm:aspect-square max-sm:px-0"
            @pointerenter="load"
            @focus="load"
            @click="customizeDashboard(customizing ? undefined : dashboard.url)"
        >
            <CheckIcon v-if="customizing" aria-hidden="true" />
            <LayoutDashboardIcon v-else aria-hidden="true" />
            <span class="max-sm:sr-only">{{ t(customizing ? 'actions.done' : 'widgets.layout.customize') }}</span>
        </Button>
    </div>
</template>
