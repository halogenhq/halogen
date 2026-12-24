<script setup lang="ts">
import type { FormAction } from '@halogenhq/core';
import { useFormActions } from './context';
import FormTriggers from './form-triggers.vue';

const { actions } = defineProps<{ actions?: FormAction[] | null }>();
const { store, shown } = useFormActions(() => actions);
</script>

<template>
    <span v-if="store && shown.length > 0" class="flex items-center gap-2">
        <FormTriggers :shown="shown" :store="store" place="hint" loading-class="h-5 w-16" />
    </span>
</template>
