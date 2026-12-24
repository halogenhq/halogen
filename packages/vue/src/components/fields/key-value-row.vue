<script setup lang="ts">
import type { KeyValue } from '@halogenhq/core';
import { ArrowDownIcon, ArrowUpIcon, Trash2Icon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';
import { SortableHandle } from '@/components/fields/sortable';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

defineProps<{
    row: { key: string; value: string };
    index: number;
    // What its buttons call it.
    name: string;
    keyLabel: string;
    valueLabel: string;
    component: KeyValue;
    // The field's, which its first row's key takes.
    id?: string;
    keyLocked: boolean;
    deletable: boolean;
    // Whether arrows move the row too.
    buttons: boolean;
    isLast: boolean;
    handle?: { value: string; instructions: string };
    ariaDescribedBy?: string;
    invalid: boolean;
    disabled: boolean;
}>();
const emit = defineEmits<{
    edit: [part: 'key' | 'value', text: string];
    blur: [];
    move: [by: number];
    remove: [];
}>();
const t = useTranslator();
</script>

<template>
    <SortableHandle v-if="handle" :value="handle.value" :label="name" :instructions="handle.instructions" />
    <Input
        :id="id"
        :value="row.key"
        :placeholder="component.keyPlaceholder ?? undefined"
        :disabled="disabled"
        :read-only="keyLocked || undefined"
        :aria-label="`${keyLabel} ${index + 1}`"
        :aria-invalid="invalid"
        :aria-describedby="ariaDescribedBy"
        @value-change="(text) => emit('edit', 'key', text)"
        @blur="emit('blur')"
    />
    <Input
        :value="row.value"
        :placeholder="component.valuePlaceholder ?? undefined"
        :disabled="disabled"
        :read-only="!!component.readOnly || !!component.withoutEditingValues || undefined"
        :aria-label="`${valueLabel} ${index + 1}`"
        :aria-invalid="invalid"
        :aria-describedby="ariaDescribedBy"
        @value-change="(text) => emit('edit', 'value', text)"
        @blur="emit('blur')"
    />
    <div
        :class="
            cn('flex items-center gap-1', buttons && '@max-md:col-[2/-1] @max-md:row-start-2 @max-md:justify-self-end')
        "
    >
        <template v-if="buttons">
            <ItemButton
                :label="t('forms.fields.key_value.move_up', { label: name })"
                :disabled="index === 0"
                @click="emit('move', -1)"
            >
                <ArrowUpIcon aria-hidden="true" />
            </ItemButton>
            <ItemButton
                :label="t('forms.fields.key_value.move_down', { label: name })"
                :disabled="isLast"
                @click="emit('move', 1)"
            >
                <ArrowDownIcon aria-hidden="true" />
            </ItemButton>
        </template>
        <ItemButton
            v-if="deletable"
            :label="`${t('forms.fields.key_value.remove')} ${index + 1}`"
            size="icon"
            @click="emit('remove')"
        >
            <Trash2Icon aria-hidden="true" />
        </ItemButton>
    </div>
</template>
