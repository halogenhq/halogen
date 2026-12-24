<script setup lang="ts">
import type { ActionItem, RecordActionState, Resource } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { InboxIcon, SearchXIcon } from '@lucide/vue';
import { computed } from 'vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import CreateLink from '@/components/create-link.vue';
import HostComponent from '@/components/host-component.vue';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { RenderHook } from '@/components/render-hook';
import { useTranslator } from '@/lib/i18n';

const { resource, tab, headerActions } = defineProps<{
    resource: Resource;
    // A search or a filter narrows the list, so records may exist but not match: it offers Reset instead.
    narrowed: boolean;
    // The label of the tab that holds none, unless it is the one that the list opens on.
    tab: string | undefined;
    createUrl: string | null;
    // The empty state offers those that the table names.
    headerActions: ActionItem[];
    states: Record<string, RecordActionState>;
}>();
defineEmits<{ reset: [] }>();
const t = useTranslator();
const table = computed(() => resource.table);
const label = computed(() => resource.pluralModelLabel);
const actions = computed(() =>
    actionsOf(headerActions)
        .filter((action) => table.value.emptyStateActions?.includes(action.name))
        // The page's header holds the actions' shortcuts.
        .map((action) => ({ ...action, keyBindings: undefined })),
);
const heading = computed(() =>
    tab
        ? t('table.empty_state.heading_in_tab', { label: label.value, tab })
        : t('table.empty_state.heading', { label: label.value }),
);
</script>

<template>
    <EmptyState
        v-if="narrowed"
        :title="t('table.no_results.heading', { label })"
        title-as="p"
        :description="t('table.no_results.description')"
    >
        <template #icon><SearchXIcon /></template>
        <template #actions>
            <Button variant="outline" @click="$emit('reset')">{{ t('table.no_results.clear') }}</Button>
        </template>
    </EmptyState>
    <template v-else-if="table.emptyStateComponent">
        <HostComponent
            :name="table.emptyStateComponent.component"
            :props="{ props: table.emptyStateComponent.props }"
        />
        <RenderHook hook="tableEmptyStateEnd" />
    </template>
    <EmptyState
        v-else
        :title="table.emptyStateHeading ?? heading"
        title-as="p"
        :description="table.emptyStateDescription ?? undefined"
    >
        <template #icon>
            <Icon v-if="table.emptyStateIcon" :name="table.emptyStateIcon" />
            <InboxIcon v-else />
        </template>
        <template v-if="actions.length > 0 || createUrl" #actions>
            <ResourceHeaderActions
                v-if="actions.length > 0"
                :resource="resource"
                :actions="actions"
                :states="states"
                class="w-full justify-center"
            >
                <template v-if="createUrl" #primary>
                    <Button>
                        <template #render="{ props, children }">
                            <CreateLink :href="createUrl" v-bind="props"><component :is="children" /></CreateLink>
                        </template>
                        {{ t('resources.actions.new', { label: resource.modelLabel }) }}
                    </Button>
                </template>
            </ResourceHeaderActions>
            <Button v-else-if="createUrl">
                <template #render="{ props, children }">
                    <CreateLink :href="createUrl" v-bind="props"><component :is="children" /></CreateLink>
                </template>
                {{ t('resources.actions.new', { label: resource.modelLabel }) }}
            </Button>
        </template>
        <template #end><RenderHook hook="tableEmptyStateEnd" /></template>
    </EmptyState>
</template>
