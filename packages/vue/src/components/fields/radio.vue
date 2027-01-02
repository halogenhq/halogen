<script setup lang="ts">
import { errorId, type Radio } from '@halogenhq/core';
import { toKey, type OptionsNotice } from '@halogenhq/core/choices';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ChoiceGrid } from '@/components/fields/grid';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import RadioOption from '@/components/fields/radio-option.vue';
import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
import { RadioGroup } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The value is the checked option's, a boolean for a `boolean` radio, or `null`, as a select with no choice has.
const { component, id, error, disabled } = defineProps<ControlProps<Radio> & { notice?: OptionsNotice | null }>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

const options = computed(
    () =>
        component.options ??
        (component.boolean
            ? [
                  { value: 'true', label: t('values.true') },
                  { value: 'false', label: t('values.false') },
              ]
            : []),
);
const items = computed(() =>
    options.value.map((option, index) => ({
        id: `${id}-${index}`,
        option,
        description: component.descriptions?.[option.value],
        unavailable: component.disabledOptions?.includes(option.value) ?? false,
        disabled,
        invalid: !!error,
        card: component.cards ? { icon: component.icons?.[option.value], inline: component.inline } : undefined,
    })),
);
</script>

<template>
    <FieldSet :data-invalid="!!error">
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <RadioGroup
            :id="id"
            :name="component.name"
            :required="component.required"
            :disabled="disabled"
            :value="toKey(value)"
            :aria-labelledby="`${id}-legend`"
            :aria-invalid="!!error"
            :aria-describedby="ariaDescribedBy"
            :class="
                cn(
                    component.cards && 'gap-3',
                    component.inline && ['flex flex-wrap', !component.cards && 'gap-x-6 gap-y-3'],
                    // Without options it takes no gap above the text that says why.
                    items.length === 0 && 'absolute',
                )
            "
            @value-change="
                (next: string | null) =>
                    emit('change', next === null ? null : component.boolean ? next === 'true' : next)
            "
            @focusout="emit('blur')"
        >
            <ChoiceGrid
                v-if="component.columns && !component.inline"
                :columns="gridColumns(component.columns)"
                :direction="component.gridDirection"
                class="gap-3"
            >
                <RadioOption v-for="item in items" :key="item.option.value" v-bind="item" />
            </ChoiceGrid>
            <template v-else>
                <RadioOption v-for="item in items" :key="item.option.value" v-bind="item" />
            </template>
        </RadioGroup>
        <FieldDescription v-if="notice" :role="notice.role">{{ notice.text }}</FieldDescription>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
