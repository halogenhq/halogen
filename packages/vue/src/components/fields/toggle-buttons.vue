<script lang="ts">
import type { ActionSize } from '@halogenhq/core';

const sizes: Record<ActionSize, 'sm' | 'default' | 'lg'> = { xs: 'sm', sm: 'sm', md: 'default', lg: 'lg' };
</script>

<script setup lang="ts">
import { errorId, type ToggleButtons } from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { toKey } from '@/components/fields/select-parts';
import ToggleOption from '@/components/fields/toggle-option.vue';
import { useParts } from '@/components/fields/use-parts';
import { FieldError, FieldSet } from '@/components/ui/field';
import { ToggleGroup } from '@/components/ui/toggle-group';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

const { component, value, id, error, disabled } = defineProps<ControlProps<ToggleButtons>>();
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
const chosen = computed(() => toKey(value));
const pressed = computed(() => {
    if (component.multiple) return Array.isArray(value) ? value.map(String) : [];
    return chosen.value === null ? [] : [chosen.value];
});

const layout = computed(() =>
    component.columns ? choiceLayout(gridColumns(component.columns), component.gridDirection) : null,
);
const group = useTemplateRef<ComponentPublicInstance>('group');
const parts = useParts(
    () => elementOf(group.value),
    () => !!component.grouped && !layout.value,
);
const joined = computed(() => !!component.grouped && !layout.value && !parts.value);
const spacing = computed(() => (joined.value ? 0 : 2));
const style = computed(() => {
    if (layout.value) return layout.value.style;
    const columns = parts.value?.columns;
    return columns ? { gridTemplateColumns: `repeat(${columns}, max-content)` } : undefined;
});

function choose(next: string[]) {
    if (component.multiple) return emit('change', next);
    const option = next.find((candidate) => candidate !== chosen.value) ?? next[0];
    if (option !== undefined) return emit('change', component.boolean ? option === 'true' : option);
    if (component.nullable) emit('change', null);
}
</script>

<template>
    <!-- A fieldset is at least as wide as its content, so without `min-w-0` the joined row would widen the field past its
    column rather than part. -->
    <FieldSet :data-invalid="!!error" class="min-w-0">
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <ToggleGroup
            :id="id"
            ref="group"
            :multiple="!!component.multiple"
            :value="pressed"
            :disabled="disabled"
            variant="outline"
            :size="sizes[component.size ?? 'md']"
            :spacing="spacing"
            :aria-labelledby="`${id}-legend`"
            :aria-describedby="ariaDescribedBy"
            :class="
                cn(
                    !joined && 'flex-wrap',
                    parts?.columns && 'grid',
                    (component.fullWidth || layout) && 'w-full',
                    // A phone's row fills its field, for the thumb.
                    joined && 'max-sm:w-full',
                    layout?.className,
                    layout && 'gap-2',
                )
            "
            :style="style"
            @value-change="choose"
            @focusout="emit('blur')"
        >
            <ToggleOption
                v-for="option in options"
                :key="option.value"
                :component="component"
                :option="option"
                :joined="joined"
                :invalid="!!error"
            />
        </ToggleGroup>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
