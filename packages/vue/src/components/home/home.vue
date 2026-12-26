<script setup lang="ts">
import { homeGroups, homeRecords, type DashboardProps } from '@halogenhq/core';
import { computed } from 'vue';
import { ItemGroup } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useIsHydrated } from '@/lib/use-hydrated';
import HiddenResources from './hidden-resources.vue';
import HomeGuide from './home-guide.vue';
import HomeSection from './home-section.vue';
import PageCard from './page-card.vue';
import RecentRecords from './recent-records.vue';

// The panel's home without a dashboard of the host's.
const { guide, hiddenResources = [] } = defineProps<{
    guide?: DashboardProps['guide'];
    hiddenResources?: DashboardProps['hiddenResources'];
}>();
const t = useTranslator();
const auth = useAuth();
const panel = usePanel();
const isHydrated = useIsHydrated();
const records = computed(() => (isHydrated.value ? homeRecords({ auth: auth.value, panel: panel.value }) : []));
const groups = computed(() => homeGroups(panel.value));
const isEmpty = computed(
    () => !guide && hiddenResources.length === 0 && records.value.length === 0 && groups.value.length === 0,
);
</script>

<template>
    <p v-if="isEmpty" class="text-sm text-muted-foreground">{{ t('home.empty') }}</p>
    <div v-else class="flex flex-col gap-6">
        <HiddenResources v-if="hiddenResources.length > 0" :resources="hiddenResources" />
        <HomeGuide v-if="guide" :guide="guide" />
        <HomeSection v-if="records.length > 0" :title="t('home.recent')">
            <RecentRecords :records="records" />
        </HomeSection>
        <HomeSection v-for="(group, index) in groups" :key="index" :title="group.label">
            <ItemGroup class="grid grid-cols-[repeat(auto-fill,minmax(min(20rem,100%),1fr))]">
                <PageCard v-for="({ item, create }, at) in group.items" :key="at" :item="item" :create="create" />
            </ItemGroup>
        </HomeSection>
    </div>
</template>
