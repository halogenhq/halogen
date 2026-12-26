<script setup lang="ts">
import type { Resource } from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { Link, usePage } from '@inertiajs/vue3';
import CreateLink from '@/components/create-link.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

defineProps<{
    resource: Resource;
    // A simple resource's opens a modal over the list.
    isSimple: boolean;
    size?: 'lg';
}>();
defineSlots<{ icon?: () => unknown }>();
const page = usePage();
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <Button :size="size" class="max-w-full">
        <template #render="{ props, children }">
            <Link v-if="isSimple" :href="recordModalUrl(page.url, null)" v-bind="{ ...RECORD_MODAL_VISIT, ...props }">
                <component :is="children" />
            </Link>
            <CreateLink v-else :href="`${panel.path}/${resource.slug}/create`" v-bind="props">
                <component :is="children" />
            </CreateLink>
        </template>
        <slot name="icon" />
        <span class="truncate">{{ t('resources.actions.new', { label: resource.modelLabel }) }}</span>
    </Button>
</template>
