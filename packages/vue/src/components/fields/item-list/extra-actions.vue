<script setup lang="ts">
import type { FormAction, FormStore } from '@halogenhq/core';
import FormActionTrigger from '@/components/fields/form-action-trigger.vue';
import { useShownActions } from '@/components/fields/form-actions';

// They run on the item.
const { actions, item } = defineProps<{ actions: FormAction[]; item: FormStore }>();
const shown = useShownActions(item, () => actions);
</script>

<template>
    <FormActionTrigger
        v-for="{ action, state } in shown"
        :key="action.name"
        :action="action"
        :state="state"
        :store="item"
        place="affix"
    />
</template>
