<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowRightIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { Section } from '@/components/patterns/section';
import WhenShown from '@/components/when-shown.vue';
import { useTranslator } from '@/lib/i18n';
import ActivityList from './activity-list.vue';
import TimelineLoading from './timeline-loading.vue';

// Loads as the section scrolls into view, and then a page at a time.
const { url } = defineProps<{ url?: string | null }>();
const t = useTranslator();
</script>

<template>
    <Section :title="t('activity.heading')">
        <template v-if="url" #actions>
            <Button variant="link" size="sm" class="-me-1.75">
                <template #render="{ props, children }">
                    <Link :href="url" v-bind="props"><component :is="children" /></Link>
                </template>
                {{ t('activity.view_all') }}
                <ArrowRightIcon aria-hidden="true" data-icon="inline-end" class="rtl:rotate-180" />
            </Button>
        </template>
        <WhenShown prop="activity">
            <ActivityList />
            <template #fallback><TimelineLoading /></template>
        </WhenShown>
    </Section>
</template>
