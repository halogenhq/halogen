<script setup lang="ts">
import { hasSuffix, isLocked, hasPrefix, type SelectChoice } from '@halogenhq/core/choices';
import { XIcon } from '@lucide/vue';
import { ComboboxClear, ComboboxInput } from '@ui-sdk/vue/combobox';
import { useTemplateRef, type ComponentPublicInstance } from 'vue';
import { InsideLabel } from '@/components/fields/field-label';
import GroupControl from '@/components/fields/group-control.vue';
import { ComboboxTrigger } from '@/components/ui/combobox';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import ChoiceAffix from './choice-affix.vue';

// The input of a single combobox, after it its clear button and then its chevron, with the `actions` slot before them,
// which the registry's own input has no place for. The list opens beside its box, as wide as it.
defineProps<{ choice: SelectChoice }>();
const emit = defineEmits<{ blur: [] }>();
defineSlots<{ actions?: () => unknown }>();
const t = useTranslator();
const input = useTemplateRef<ComponentPublicInstance>('input');
defineExpose({ input: () => elementOf(input.value) as HTMLInputElement | null });
</script>

<template>
    <InputGroup>
        <InsideLabel v-if="choice.labelInside" :id="choice.id" :label="choice.labelInside" />
        <InputGroupAddon v-if="hasPrefix(choice)" align="inline-start">
            <ChoiceAffix :choice="choice" side="prefix" />
        </InputGroupAddon>
        <ComboboxInput
            :id="choice.id"
            ref="input"
            :disabled="choice.disabled"
            :aria-invalid="choice.invalid"
            :aria-describedby="choice.describedBy"
            :placeholder="isLocked(choice) && !choice.waiting ? undefined : choice.placeholder"
            @blur="emit('blur')"
        >
            <template #render="{ props }"><GroupControl v-bind="props" class="text-ellipsis" /></template>
        </ComboboxInput>
        <InputGroupAddon v-if="!isLocked(choice) || hasSuffix(choice)" align="inline-end">
            <ChoiceAffix :choice="choice" side="suffix" />
            <template v-if="!isLocked(choice)">
                <slot name="actions" />
                <ComboboxClear v-if="choice.clearable" :aria-label="t('actions.clear')">
                    <template #render="{ props, children }">
                        <InputGroupButton v-bind="props" size="icon-xs" variant="ghost">
                            <component :is="children" />
                        </InputGroupButton>
                    </template>
                    <XIcon />
                </ComboboxClear>
                <ComboboxTrigger
                    :aria-label="t('forms.fields.select.show_options')"
                    class="data-pressed:bg-transparent"
                >
                    <template #render="{ props, children }">
                        <InputGroupButton v-bind="props" size="icon-xs" variant="ghost">
                            <component :is="children" />
                        </InputGroupButton>
                    </template>
                </ComboboxTrigger>
            </template>
        </InputGroupAddon>
    </InputGroup>
</template>
