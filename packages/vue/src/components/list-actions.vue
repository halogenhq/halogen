<script setup lang="ts">
import type { ResourcesIndexProps, WithOnceProps } from '@halogenhq/core';
import { PlusIcon } from '@lucide/vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import CreateButton from '@/components/create-button.vue';

// The list's header actions, after the New button.
defineProps<
    Pick<
        WithOnceProps<ResourcesIndexProps, 'resource'>,
        'resource' | 'headerActions' | 'actionStates' | 'canCreate' | 'simple'
    >
>();
</script>

<template>
    <ResourceHeaderActions :resource="resource" :actions="headerActions" :states="actionStates" deep-links>
        <template v-if="canCreate" #primary>
            <CreateButton size="lg" :resource="resource" :is-simple="!!simple">
                <template #icon><PlusIcon data-icon="inline-start" /></template>
            </CreateButton>
        </template>
    </ResourceHeaderActions>
</template>
