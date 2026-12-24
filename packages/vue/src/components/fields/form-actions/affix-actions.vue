<script setup lang="ts">
import type { FormAction } from '@halogenhq/core';
import { InputGroupAddon } from '@/components/ui/input-group';
import { useFormActions } from './context';
import FormTriggers from './form-triggers.vue';

const { actions } = defineProps<{ actions?: FormAction[] | null; align: 'inline-start' | 'inline-end' }>();
const { store, shown } = useFormActions(() => actions);
</script>

<template>
    <InputGroupAddon v-if="store && shown.length > 0" :align="align">
        <FormTriggers :shown="shown" :store="store" place="affix" loading-class="size-6" />
    </InputGroupAddon>
</template>
