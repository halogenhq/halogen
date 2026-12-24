<script setup lang="ts">
import type { ResourcesIndexProps, WithOnceProps } from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { Link, usePage } from '@inertiajs/vue3';
import { PlusIcon } from '@lucide/vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import CreateLink from '@/components/create-link.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The list's header actions, after the New button, which a simple resource's opens in a modal.
defineProps<
    Pick<
        WithOnceProps<ResourcesIndexProps, 'resource'>,
        'resource' | 'headerActions' | 'actionStates' | 'canCreate' | 'simple'
    >
>();
const page = usePage();
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <ResourceHeaderActions :resource="resource" :actions="headerActions" :states="actionStates" deep-links>
        <template v-if="canCreate" #primary>
            <Button size="lg">
                <template #render="{ props, children }">
                    <Link
                        v-if="simple"
                        :href="recordModalUrl(page.url, null)"
                        v-bind="{ ...RECORD_MODAL_VISIT, ...props }"
                    >
                        <component :is="children" />
                    </Link>
                    <CreateLink v-else :href="`${panel.path}/${resource.slug}/create`" v-bind="props">
                        <component :is="children" />
                    </CreateLink>
                </template>
                <PlusIcon data-icon="inline-start" />
                {{ t('resources.actions.new', { label: resource.modelLabel }) }}
            </Button>
        </template>
    </ResourceHeaderActions>
</template>
