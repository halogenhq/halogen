<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The triggers, with the action's menu, tooltip and confirmation, load with the first form action that shows, so that a
// form without actions, such as the login form, loads none of them.
const FormActionTrigger = lazyPart(() => import('@/components/fields/form-action-trigger.vue'));
</script>

<script setup lang="ts">
import type { FormAction, FormStore, RecordActionState } from '@halogenhq/core';
import type { Place } from '@/components/fields/form-action-trigger.vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';

defineProps<{
    shown: { action: FormAction; state: RecordActionState }[];
    store: FormStore;
    place: Place;
    // What holds the triggers' place while they load.
    loadingClass: string;
}>();
</script>

<template>
    <PartSuspense>
        <FormActionTrigger
            v-for="{ action, state } in shown"
            :key="action.name"
            :action="action"
            :state="state"
            :store="store"
            :place="place"
        />
        <template #fallback><Skeleton :class="loadingClass" /></template>
    </PartSuspense>
</template>
