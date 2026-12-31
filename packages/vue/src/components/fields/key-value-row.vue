<script setup lang="ts">
import type { KeyValue } from '@halogenhq/core';
import { Trash2Icon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import { SortableButtons, SortableHandle } from '@/components/fields/sortable';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldError } from '@/components/ui/field';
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
    valueLocked: boolean;
    // Why the row isn't saved as it is typed.
    fault?: 'repeated' | 'missing' | null;
    faultId: string;
    deletable: boolean;
    // Whether arrows move the row too.
    buttons: boolean;
    handle?: { value: string; instructions: string };
    ariaDescribedBy?: string;
    invalid: boolean;
    disabled: boolean;
}>();
const emit = defineEmits<{
    edit: [part: 'key' | 'value', text: string];
    blur: [];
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
        :aria-invalid="invalid || !!fault"
        :aria-describedby="[ariaDescribedBy, fault && faultId].filter(Boolean).join(' ') || undefined"
        @value-change="(text) => emit('edit', 'key', text)"
        @blur="emit('blur')"
    />
    <Input
        :value="row.value"
        :placeholder="component.valuePlaceholder ?? undefined"
        :disabled="disabled"
        :read-only="valueLocked || undefined"
        :aria-label="`${valueLabel} ${index + 1}`"
        :aria-invalid="invalid"
        :aria-describedby="ariaDescribedBy"
        @value-change="(text) => emit('edit', 'value', text)"
        @blur="emit('blur')"
    />
    <!-- A row that has no room for the buttons folds them into a menu. -->
    <div v-if="handle && buttons" class="@md:hidden">
        <MovesMenu :title="name">
            <SortableMoves :value="handle.value" />
            <DropdownMenuItem v-if="deletable" @click="emit('remove')">
                {{ t('forms.fields.key_value.remove') }}
            </DropdownMenuItem>
        </MovesMenu>
    </div>
    <div :class="cn('flex items-center gap-1', buttons && '@max-md:hidden')">
        <SortableButtons v-if="handle && buttons" :value="handle.value" :label="name" />
        <ItemButton
            v-if="deletable"
            :label="`${t('forms.fields.key_value.remove')} ${index + 1}`"
            size="icon"
            @click="emit('remove')"
        >
            <Trash2Icon aria-hidden="true" />
        </ItemButton>
    </div>
    <FieldError v-if="fault" :id="faultId" :class="handle ? 'col-start-2 -col-end-1' : 'col-span-full'">{{
        t(`forms.fields.key_value.${fault}`)
    }}</FieldError>
</template>
