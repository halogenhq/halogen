<script setup lang="ts">
import { activeItem, type ActionItem, type RecordActionState, type Resource } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { blankListDescription } from '@halogenhq/core/table';
import { usePage } from '@inertiajs/vue3';
import { InboxIcon, SearchXIcon } from '@lucide/vue';
import { computed } from 'vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import CreateButton from '@/components/create-button.vue';
import HostComponent from '@/components/host-component.vue';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { RenderHook } from '@/components/render-hook';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

const { resource, tab, isBlank, canCreate, headerActions } = defineProps<{
    resource: Resource;
    // A search or a filter narrows the list, so records may exist but not match: it offers Reset instead.
    narrowed: boolean;
    // The label of the tab that holds none, unless it is the one that the list opens on.
    tab: string | undefined;
    // The resource has no record yet, so its New button stands here rather than in the page's header.
    isBlank: boolean;
    canCreate: boolean;
    isSimple: boolean;
    // The empty state offers those that the table names.
    headerActions: ActionItem[];
    states: Record<string, RecordActionState>;
}>();
defineEmits<{ reset: [] }>();
const t = useTranslator();
const panel = usePanel();
const page = usePage();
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
        : t(isBlank ? 'table.empty_state.heading_blank' : 'table.empty_state.heading', { label: label.value }),
);
const creates = computed(() => isBlank && canCreate);
const icon = computed(
    () => table.value.emptyStateIcon ?? (isBlank ? activeItem(panel.value.navigation, page.url)?.icon : undefined),
);
const description = computed(
    () =>
        table.value.emptyStateDescription ??
        (creates.value && !table.value.emptyStateHeading
            ? blankListDescription(t, resource, panel.value.locale)
            : undefined),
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
    <EmptyState v-else :title="table.emptyStateHeading ?? heading" title-as="p" :description="description">
        <template #icon>
            <Icon v-if="icon" :name="icon" />
            <InboxIcon v-else />
        </template>
        <template v-if="actions.length > 0 || creates" #actions>
            <ResourceHeaderActions
                v-if="actions.length > 0"
                :resource="resource"
                :actions="actions"
                :states="states"
                class="w-full justify-center"
            >
                <template v-if="creates" #primary>
                    <CreateButton :resource="resource" :is-simple="isSimple" />
                </template>
            </ResourceHeaderActions>
            <CreateButton v-else-if="creates" :resource="resource" :is-simple="isSimple" />
        </template>
        <template #end><RenderHook hook="tableEmptyStateEnd" /></template>
    </EmptyState>
</template>
