<script setup lang="ts">
import { PasswordInput, PasswordInputControl } from '@ui-sdk/vue/password-input';
import type { InputHTMLAttributes } from 'vue';
import GroupControl from '@/components/fields/group-control.vue';
import { InputGroup } from '@/components/ui/input-group';

// A revealable password is Password Input's: it holds the value and the field's state, and sets the input's type.
const { control } = defineProps<{
    value: string;
    name: string;
    required?: boolean;
    control: Omit<InputHTMLAttributes, 'type' | 'value'> & { id: string; disabled: boolean; readOnly?: boolean };
}>();
const emit = defineEmits<{ valueChange: [value: string]; blur: [] }>();
</script>

<template>
    <PasswordInput
        :value="value"
        :name="name"
        :required="required"
        :disabled="control.disabled"
        :read-only="control.readOnly"
        :auto-complete="control.autocomplete as 'new-password'"
        @value-change="(next) => emit('valueChange', next)"
    >
        <template #render="{ props, children }">
            <InputGroup v-bind="props" :aria-disabled="control.disabled || undefined">
                <component :is="children" />
            </InputGroup>
        </template>
        <PasswordInputControl
            :id="control.id"
            :placeholder="control.placeholder"
            :maxlength="control.maxlength"
            :minlength="control.minlength"
            :aria-invalid="control['aria-invalid']"
            :aria-describedby="control['aria-describedby']"
            @blur="emit('blur')"
        >
            <template #render="{ props }"><GroupControl v-bind="props" /></template>
        </PasswordInputControl>
        <slot />
    </PasswordInput>
</template>
