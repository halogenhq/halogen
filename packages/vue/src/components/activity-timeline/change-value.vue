<script setup lang="ts">
import { isPresented, type ActivityChange, type FieldComponent } from '@halogenhq/core';
import { computed } from 'vue';
import FieldValue from '@/components/entries/field-value.vue';
import { useTranslator } from '@/lib/i18n';

// A value of a change, as the record's View page formats its field.
const { change, value } = defineProps<{ change: ActivityChange; value: unknown }>();
const t = useTranslator();
const field = computed(() => {
    const component = change.component as FieldComponent | undefined;
    return component && isPresented(component) ? { ...component, hiddenLabel: true } : undefined;
});
</script>

<template>
    <span v-if="value === null || value === undefined || value === ''" class="text-muted-foreground italic">{{
        t('activity.empty_value')
    }}</span>
    <FieldValue v-else-if="field" :component="field" :value="value" />
    <span v-else class="wrap-anywhere">{{ typeof value === 'string' ? value : JSON.stringify(value) }}</span>
</template>
