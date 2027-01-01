<script setup lang="ts">
import { descriptionId, titleId, type CheckboxList, type SelectOption } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import ChoiceCard from '@/components/fields/choice-card.vue';
import { ChoiceGrid } from '@/components/fields/grid';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';

const { component, options, from, id, checked, disabledOptions, disabled } = defineProps<{
    component: CheckboxList;
    options: SelectOption[];
    // The place of the first option among those that the field shows.
    from: number;
    id: string;
    checked: string[];
    disabledOptions: Set<string>;
    invalid: boolean;
    disabled: boolean;
}>();
const emit = defineEmits<{ check: [value: string, on: boolean]; blur: [] }>();

const full = computed(() => component.maxItems != null && checked.length >= component.maxItems);
const items = computed(() =>
    options.map((option, index) => {
        const isChecked = checked.includes(option.value);
        return {
            ...option,
            // The first checkbox has the field's id, which a failed save focuses.
            id: from + index === 0 ? id : `${id}-${from + index}`,
            isChecked,
            icon: component.icons?.[option.value] ?? option.icon,
            description: component.descriptions?.[option.value] ?? option.description,
            unavailable: disabled || disabledOptions.has(option.value) || (full.value && !isChecked),
        };
    }),
);
</script>

<template>
    <ChoiceGrid :columns="gridColumns(component.columns ?? {})" :direction="component.gridDirection" class="gap-3">
        <template v-if="component.cards">
            <ChoiceCard
                v-for="option in items"
                :id="option.id"
                :key="option.value"
                :option="option"
                :description="option.description"
                :icon="option.icon"
                :unavailable="option.unavailable"
            >
                <!-- The card has the ring. -->
                <Checkbox
                    :id="option.id"
                    :checked="option.isChecked"
                    :disabled="option.unavailable"
                    :aria-invalid="invalid"
                    :aria-labelledby="titleId(option.id)"
                    :aria-describedby="option.description ? descriptionId(option.id) : undefined"
                    class="focus-visible:ring-0"
                    @checked-change="(on) => emit('check', option.value, on === true)"
                    @blur="emit('blur')"
                />
            </ChoiceCard>
        </template>
        <Field
            v-for="option in items"
            v-else
            :key="option.value"
            orientation="horizontal"
            :class="option.description ? undefined : 'choice-row'"
            :data-disabled="option.unavailable || undefined"
        >
            <Checkbox
                :id="option.id"
                :checked="option.isChecked"
                :disabled="option.unavailable"
                :aria-invalid="invalid"
                :aria-describedby="option.description ? descriptionId(option.id) : undefined"
                @checked-change="(on) => emit('check', option.value, on === true)"
                @blur="emit('blur')"
            />
            <FieldContent>
                <FieldLabel :for="option.id" class="font-normal">{{ option.label }}</FieldLabel>
                <FieldDescription v-if="option.description" :id="descriptionId(option.id)">
                    {{ option.description }}
                </FieldDescription>
            </FieldContent>
        </Field>
    </ChoiceGrid>
</template>
