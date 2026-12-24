<script setup lang="ts">
import type { FormAction } from '@halogenhq/core';
import { useFormActions } from './context';
import FormTriggers from './form-triggers.vue';

// An action among the form's components or in a section's header writes nothing.
const { actions } = defineProps<{ actions: FormAction[] }>();
const { store, shown } = useFormActions(() => actions);
</script>

<template>
    <div v-if="store && shown.length > 0" class="flex flex-wrap items-center gap-2">
        <FormTriggers :shown="shown" :store="store" place="row" loading-class="h-8 w-24" />
    </div>
</template>
