<script setup lang="ts">
import { isLocked, type SelectChoice } from '@halogenhq/core/choices';
import { FieldLabel } from '@/components/ui/field';
import { SelectTrigger } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import ChoiceAffix from './choice-affix.vue';

// A select that can't change shows no chevron, which offers nothing to open.
defineProps<{
    choice: SelectChoice;
    // Whether a `ClearButton` sits before the chevron.
    clears?: boolean;
}>();
const emit = defineEmits<{ blur: [] }>();
</script>

<template>
    <!-- A button holds no label, so the one tied to it is for screen readers. -->
    <FieldLabel v-if="choice.labelInside" :for="choice.id" class="sr-only" :data-field-control="choice.id">
        {{ choice.labelInside }}
    </FieldLabel>
    <!-- The input's text size on a phone, where a smaller one would zoom the page on focus. -->
    <SelectTrigger
        :id="choice.id"
        :aria-invalid="choice.invalid"
        :aria-describedby="choice.describedBy"
        :class="cn('w-full max-md:text-base', isLocked(choice) && '[&>svg:last-child]:hidden')"
        @blur="emit('blur')"
    >
        <span :class="cn('flex min-w-0 flex-1 items-center gap-2', clears && 'pe-8')">
            <span v-if="choice.labelInside" aria-hidden="true" class="min-w-0 truncate font-medium text-foreground">{{
                choice.labelInside
            }}</span>
            <ChoiceAffix :choice="choice" side="prefix" />
            <slot />
            <ChoiceAffix :choice="choice" side="suffix" />
        </span>
    </SelectTrigger>
</template>
