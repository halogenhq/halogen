<script setup lang="ts">
import { descriptionId, titleId, type Icon as IconName, type SelectOption } from '@halogenhq/core';
import Icon from '@/components/icon.vue';
import { Field, FieldContent, FieldDescription, FieldLabel, FieldTitle } from '@/components/ui/field';

// An option as a card, which shadcn calls a choice card: all of it chooses the option. Its title alone names the control,
// which takes `aria-labelledby`, and the description describes it.
defineProps<{
    id: string;
    option: SelectOption;
    description?: string;
    icon?: IconName;
    unavailable: boolean;
}>();
</script>

<template>
    <FieldLabel :for="id" class="pointer-coarse:*:data-[slot=field]:py-3">
        <Field orientation="horizontal" :data-disabled="unavailable || undefined">
            <Icon
                v-if="icon"
                :name="icon"
                aria-hidden="true"
                class="mt-0.5 size-4 shrink-0 text-muted-foreground group-data-[disabled=true]/field:opacity-50"
            />
            <FieldContent class="wrap-anywhere">
                <FieldTitle :id="titleId(id)">{{ option.label }}</FieldTitle>
                <FieldDescription v-if="description" :id="descriptionId(id)">{{ description }}</FieldDescription>
            </FieldContent>
            <slot />
        </Field>
    </FieldLabel>
</template>
