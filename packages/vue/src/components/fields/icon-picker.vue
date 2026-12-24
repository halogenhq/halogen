<script setup lang="ts">
import { errorId, iconLabel, type Icon as IconName, type IconPicker } from '@halogenhq/core';
import { ChevronDownIcon } from '@lucide/vue';
import { computed, ref, useTemplateRef } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import IconOptions from '@/components/fields/icon-options.vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { ClearButton } from '@/components/fields/select-parts';
import Icon from '@/components/icon.vue';
import SelectButton from '@/components/patterns/select.vue';
import { Field, FieldError } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The icons load as the picker opens. Its rows share the width that a narrow place, or a scrollbar, leaves them.
const { component, value, disabled } = defineProps<ControlProps<IconPicker> & { optionsUrl: string; path: string }>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const box = useTemplateRef('box');
const open = ref(false);
const chosen = computed(() => (typeof value === 'string' && value !== '' ? (value as IconName) : null));
const clearable = computed(() => component.nullable && !component.required && chosen.value !== null && !disabled);

function choose(icon: string) {
    emit('change', icon);
    open.value = false;
}

function clear() {
    emit('change', null);
    box.value?.querySelector<HTMLElement>('[aria-haspopup]')?.focus();
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <div ref="box" class="relative">
            <Popover v-model:open="open">
                <PopoverTrigger>
                    <template #render="{ props, children }">
                        <SelectButton
                            v-bind="props"
                            :id="id"
                            type="button"
                            :disabled="disabled"
                            :aria-invalid="!!error"
                            :aria-describedby="ariaDescribedBy"
                            class="max-md:text-base"
                            @blur="emit('blur')"
                        >
                            <component :is="children" />
                        </SelectButton>
                    </template>
                    <span v-if="chosen === null" class="truncate text-muted-foreground">
                        {{ component.placeholder ?? t('forms.fields.icon.pick') }}
                    </span>
                    <span v-else :class="cn('flex min-w-0 items-center gap-2', clearable && 'pe-8')">
                        <Icon :name="chosen" aria-hidden="true" class="size-4 shrink-0"><template #missing /></Icon>
                        <span class="truncate">{{ iconLabel(chosen) }}</span>
                    </span>
                    <ChevronDownIcon v-if="!disabled" class="text-muted-foreground" />
                </PopoverTrigger>
                <PopoverContent align="start" class="w-auto max-w-(--available-width) gap-2 p-2">
                    <IconOptions
                        :url="`${optionsUrl}/fields/${encodeURIComponent(path)}/options`"
                        :label="component.label"
                        :chosen="chosen"
                        @select="choose"
                    />
                </PopoverContent>
            </Popover>
            <ClearButton v-if="clearable" :aria-label="t('forms.fields.icon.clear')" @click="clear" />
        </div>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
