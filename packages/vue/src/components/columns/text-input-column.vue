<script setup lang="ts">
import { colorClass, isBlankText, type Color, type ResourceRecord, type TextInputColumn } from '@halogenhq/core';
import { numberInputText, readNumber, steppedText } from '@halogenhq/core/number-input';
import { focusCellBeside, type CellWrite } from '@halogenhq/core/table';
import { isComposing } from '@ui-sdk/core';
import { computed, ref, watch } from 'vue';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import Icon from '@/components/icon.vue';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
import { useFormattingLocale } from '@/lib/format';
import { useNavigation } from '@/lib/use-row-navigation';

// A number input reads what is typed in the page's formatting locale and steps with the arrows, as a form's does.
// Enter goes to the same column of the next row, and with Shift of the one before it. The input saves as it is left.
const { column, value, write } = defineProps<{
    column: TextInputColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
}>();

const { error, save, disabled } = useCellWrite(() => write);
useNavigation('cells', () => !disabled.value);

const locale = useFormattingLocale();
const isNumber = () => column.type === 'number';
const shown = () =>
    isNumber() ? numberInputText(value, locale.value) : value === null || value === undefined ? '' : String(value);
const draft = ref(shown());
// A save that lands, or a rollback, restarts the draft.
watch(shown, (text) => (draft.value = text));

const number = computed(() => (isNumber() ? readNumber(draft.value, locale.value) : null));

function commit() {
    if (draft.value === shown()) return;
    const blank = isBlankText(draft.value);
    if (blank && column.nullable === true) return save(null);
    save(isNumber() && !blank ? number.value : draft.value);
}

function onKeydown(event: KeyboardEvent) {
    if (isComposing(event)) return;
    if (event.key === 'Enter' && !focusCellBeside(event.target as HTMLElement, event.shiftKey ? -1 : 1)) commit();
    if (event.key === 'Escape') draft.value = shown();
    const stepped = isNumber() ? steppedText(draft.value, event, locale.value, column.step ?? 1) : null;
    if (stepped === null) return;
    event.preventDefault();
    draft.value = stepped;
}

const iconClass = (color: Color | null | undefined) => color && colorClass(color, 'solidText');
</script>

<template>
    <CellControl :error="error" fills>
        <InputGroup :aria-disabled="disabled || undefined" class="h-7 min-w-32">
            <InputGroupInput
                v-model="draft"
                :type="isNumber() ? 'text' : (column.type ?? 'text')"
                :role="isNumber() ? 'spinbutton' : undefined"
                :inputmode="column.inputMode ?? (isNumber() ? 'decimal' : undefined)"
                :aria-valuenow="typeof number === 'number' ? number : undefined"
                :placeholder="column.placeholder ?? undefined"
                :disabled="disabled"
                :aria-label="column.label"
                :aria-invalid="!!error"
                @blur="commit"
                @keydown="onKeydown"
            />
            <InputGroupAddon v-if="column.prefix || column.prefixIcon" align="inline-start">
                <InputGroupText v-if="column.prefix"><bdi>{{ column.prefix }}</bdi></InputGroupText>
                <Icon
                    v-if="column.prefixIcon"
                    :name="column.prefixIcon"
                    aria-hidden="true"
                    :class="iconClass(column.prefixIconColor)"
                />
            </InputGroupAddon>
            <InputGroupAddon v-if="column.suffix || column.suffixIcon" align="inline-end">
                <Icon
                    v-if="column.suffixIcon"
                    :name="column.suffixIcon"
                    aria-hidden="true"
                    :class="iconClass(column.suffixIconColor)"
                />
                <InputGroupText v-if="column.suffix"><bdi>{{ column.suffix }}</bdi></InputGroupText>
            </InputGroupAddon>
        </InputGroup>
    </CellControl>
</template>
