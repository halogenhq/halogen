<script setup lang="ts">
import { isPresented, type ActivityChange, type FieldComponent } from '@halogenhq/core';
import { changeOptionLabel, heldItems } from '@halogenhq/core/activity';
import { computed } from 'vue';
import FieldValue from '@/components/entries/field-value.vue';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import ItemList from './item-list.vue';

// A value of a change, as the record's View page formats its field.
const { change, value } = defineProps<{ change: ActivityChange; value: unknown }>();
const t = useTranslator();
const locale = useFormattingLocale();
const empty = computed(() => value === null || value === undefined || value === '');
const items = computed(() => (empty.value ? undefined : heldItems(change, value, t, locale.value)));
const title = computed(() => changeOptionLabel(change, value));
const field = computed(() => {
    const component = change.component as FieldComponent | undefined;
    return component && isPresented(component) ? { ...component, hiddenLabel: true } : undefined;
});
const text = computed(() => {
    const shown = title.value ?? value;
    return typeof shown === 'string' ? shown : JSON.stringify(shown);
});
</script>

<template>
    <span v-if="empty" class="text-muted-foreground italic">{{ t('activity.empty_value') }}</span>
    <ItemList v-else-if="items" :items="items" held />
    <FieldValue v-else-if="field" :component="field" :value="value" :option-label="title" />
    <span v-else class="wrap-anywhere">{{ text }}</span>
</template>
