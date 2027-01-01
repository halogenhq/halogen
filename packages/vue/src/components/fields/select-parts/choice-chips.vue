<script setup lang="ts">
import { isLocked, type SelectChoice } from '@halogenhq/core/choices';
import { computed } from 'vue';
import ValueChips, { CHIPS_BOX } from '@/components/fields/value-chips.vue';
import { ComboboxChips, ComboboxChipsInput } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ChoiceAffix from './choice-affix.vue';

const { choice } = defineProps<{ choice: SelectChoice; label: (key: string) => string }>();
const emit = defineEmits<{ reorder: [keys: string[]]; blur: [] }>();
defineSlots<{ actions?: () => unknown }>();
const t = useTranslator();
const locked = computed(() => isLocked(choice));
</script>

<template>
    <ComboboxChips :class="cn(CHIPS_BOX, choice.disabled && 'opacity-50')">
        <ChoiceAffix :choice="choice" side="prefix" />
        <ValueChips
            v-slot="{ value }"
            :name-of="label"
            :remove-label="locked ? undefined : (name) => t('forms.fields.select.remove', { label: name })"
            :reorderable="!locked && choice.reorderable"
            buttons
            @reorder="(keys) => emit('reorder', keys)"
        >
            <span v-if="choice.codes" class="contents" data-allow-mismatch="text">{{ label(value) }}</span>
            <template v-else>{{ label(value) }}</template>
        </ValueChips>
        <ComboboxChipsInput
            :id="choice.id"
            :disabled="choice.disabled"
            :aria-invalid="choice.invalid"
            :aria-describedby="choice.describedBy"
            :placeholder="locked && !choice.waiting ? undefined : choice.placeholder"
            class="placeholder:text-muted-foreground max-md:text-base"
            @blur="emit('blur')"
        />
        <slot v-if="!locked" name="actions" />
        <ChoiceAffix :choice="choice" side="suffix" />
    </ComboboxChips>
</template>
