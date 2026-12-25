<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const SharedZoneField = lazyPart(() => import('@/components/fields/date-time-picker/shared-zone-field.vue'));
</script>

<script setup lang="ts">
import type { DateTimePicker } from '@halogenhq/core';
import PartSuspense from '@/components/suspense.vue';
import { useFormSelector } from '@/lib/use-form-store';
import type { FormContext } from './context';

// The one zone of several date and time inputs, which hides once all of them do.
const { inputs, context } = defineProps<{ id: string; inputs: DateTimePicker[]; context: FormContext }>();
const { store } = context;
const values = useFormSelector(store, (form) => inputs.map(({ name }) => form.values[name]));
const hidden = useFormSelector(store, (_, shown) => inputs.every(({ name }) => shown.getField(name).state.hidden));
</script>

<template>
    <div :hidden="hidden">
        <PartSuspense><SharedZoneField :id="id" :inputs="inputs" :values="values" /></PartSuspense>
    </div>
</template>
