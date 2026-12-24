<script setup lang="ts">
import { colorClass, type SelectOption, type ToggleButtons } from '@halogenhq/core';
import { computed, mergeProps } from 'vue';
import Icon from '@/components/icon.vue';
import { ToggleGroupItem } from '@/components/ui/toggle-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useIsHydrated } from '@/lib/use-hydrated';

const { component, option, joined, invalid } = defineProps<{
    component: ToggleButtons;
    option: SelectOption;
    joined: boolean;
    invalid: boolean;
}>();

const hydrated = useIsHydrated();
const icon = computed(() => component.icons?.[option.value]);
const tooltip = computed(() => component.tooltips?.[option.value]);
const button = computed(() => ({
    value: option.value,
    disabled: component.disabledOptions?.includes(option.value) || undefined,
    'aria-invalid': invalid,
    class: cn(
        colorClass(component.colors?.[option.value] ?? 'primary', 'pressed'),
        // The item stays focusable when disabled, so it carries data-disabled rather than :disabled.
        'data-disabled:opacity-50',
        // Animating padding and shared borders would measure a partially joined row.
        component.grouped && 'transition-colors',
        (component.fullWidth || component.columns) && 'flex-1',
        joined && 'max-sm:flex-1',
        // Columns filled top to bottom flow blocks, which an inline button isn't.
        component.columns && component.gridDirection === 'column' && 'flex w-full',
    ),
}));
</script>

<template>
    <Tooltip v-if="tooltip">
        <TooltipTrigger>
            <template #render="{ props, children }">
                <ToggleGroupItem v-bind="mergeProps(props, button)"><component :is="children" /></ToggleGroupItem>
            </template>
            <Icon
                v-if="icon"
                :name="icon"
                aria-hidden="true"
                :data-icon="component.hiddenButtonLabels ? undefined : 'inline-start'"
            />
            <span :class="cn(component.hiddenButtonLabels && 'sr-only')">{{ option.label }}</span>
        </TooltipTrigger>
        <!-- In place, it would be the group's last child and take the joined buttons' end corners. -->
        <TooltipContent :container="hydrated ? body : undefined">{{ tooltip }}</TooltipContent>
    </Tooltip>
    <ToggleGroupItem v-else v-bind="button">
        <Icon
            v-if="icon"
            :name="icon"
            aria-hidden="true"
            :data-icon="component.hiddenButtonLabels ? undefined : 'inline-start'"
        />
        <span :class="cn(component.hiddenButtonLabels && 'sr-only')">{{ option.label }}</span>
    </ToggleGroupItem>
</template>
