<script setup lang="ts">
import { errorId, textValue, type Textarea } from '@halogenhq/core';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Field, FieldError } from '@/components/ui/field';
import { Textarea as TextareaControl } from '@/components/ui/textarea';
import { cn } from '@/lib/cn';

// `withoutGrammarly` asks Grammarly's extension, by the attributes that it reads, to leave the field alone.
const { component } = defineProps<ControlProps<Textarea>>();
const emit = defineEmits<ControlEmits>();

const GRAMMARLY_OFF = { 'data-gramm': 'false', 'data-gramm_editor': 'false', 'data-enable-grammarly': 'false' };
const rows = computed(() => component.rows ?? 4);
// `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`. A field stretches its
// control over its column, whatever its `cols`.
const style = computed(() => ({
    minHeight: component.autosize ? `calc(${rows.value}lh + 1rem + 2px)` : undefined,
    width: component.cols ? `calc(${component.cols}ch + 1.25rem + 2px)` : undefined,
}));
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <TextareaControl
            :id="id"
            v-bind="component.withoutGrammarly ? GRAMMARLY_OFF : {}"
            :name="component.name"
            :required="component.required"
            :disabled="disabled"
            :readonly="component.readOnly ?? undefined"
            :placeholder="component.placeholder ?? undefined"
            :maxlength="component.maxLength ?? undefined"
            :minlength="component.minLength ?? undefined"
            :rows="rows"
            :cols="component.cols ?? undefined"
            :model-value="value == null ? '' : String(value)"
            :aria-invalid="!!error"
            :aria-describedby="ariaDescribedBy"
            :style="style"
            :class="
                cn(
                    component.autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed',
                    component.cols && 'max-w-full',
                )
            "
            @update:model-value="(text) => emit('change', textValue(component, text ?? ''))"
            @blur="emit('blur')"
        />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
