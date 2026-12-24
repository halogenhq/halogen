<script lang="ts">
export type MergeField = {
    name: string;
    label: string;
    current: string;
    other: string;
    error?: string;
};

export type Side = 'current' | 'other';

const SIDES: Side[] = ['current', 'other'];
</script>

<script setup lang="ts">
import { ref } from 'vue';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Field, FieldContent, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { body } from '@/lib/body';

// Two values of each field, one to keep. Render it only while it has fields, so that each set starts at `initial`. The
// slot draws a side's value otherwise than as its text.
const { fields, initial, busy } = defineProps<{
    // Names the radios, so that two dialogs never share one.
    id: string;
    heading: string;
    description: string;
    fields: MergeField[];
    // What choosing each side reads, as "Keep mine" and "Use theirs".
    sides: Record<Side, string>;
    initial: Side;
    confirm: string;
    cancel: string;
    busy?: boolean;
}>();
const emit = defineEmits<{
    // The fields whose other value the user chose.
    confirm: [others: string[]];
    dismiss: [];
}>();
defineSlots<{ value?: (scope: { field: MergeField; side: Side }) => unknown }>();

const choices = ref<Record<string, Side>>({});
const choice = (name: string) => choices.value[name] ?? initial;

function onConfirm(event: Event) {
    // The dialog closes once the write that the choice starts has answered.
    if (busy) event.preventDefault();
    emit(
        'confirm',
        fields.map(({ name }) => name).filter((name) => choice(name) === 'other'),
    );
}
</script>

<template>
    <!-- The body holds it, since a form that renders it would hold its radios and submit on Enter in one. -->
    <AlertDialog open :container="body" @update:open="(open: boolean) => open || emit('dismiss')">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>{{ heading }}</AlertDialogTitle>
                <AlertDialogDescription>{{ description }}</AlertDialogDescription>
            </AlertDialogHeader>
            <FieldSet v-for="field in fields" :key="field.name" :data-invalid="field.error ? true : undefined">
                <FieldLegend variant="label">{{ field.label }}</FieldLegend>
                <RadioGroup
                    :name="`${id}-${field.name}`"
                    :value="choice(field.name)"
                    @value-change="(next: string | null) => (choices[field.name] = next as Side)"
                >
                    <Field v-for="side in SIDES" :key="side" orientation="horizontal">
                        <RadioGroupItem :id="`${id}-${field.name}-${side}`" :value="side" />
                        <FieldContent>
                            <FieldLabel :for="`${id}-${field.name}-${side}`" class="font-normal">
                                {{ sides[side] }}
                            </FieldLabel>
                            <div class="line-clamp-3 text-sm break-words text-muted-foreground">
                                <slot name="value" :field="field" :side="side">{{ field[side] }}</slot>
                            </div>
                        </FieldContent>
                    </Field>
                </RadioGroup>
                <FieldError v-if="field.error">{{ field.error }}</FieldError>
            </FieldSet>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ cancel }}</AlertDialogCancel>
                <AlertDialogAction :disabled="busy" @click="onConfirm">{{ confirm }}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
