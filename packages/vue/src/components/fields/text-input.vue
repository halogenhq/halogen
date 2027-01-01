<script setup lang="ts">
import { errorId, fieldWidth, formatPattern, textValue, type TextInput } from '@halogenhq/core';
import {
    amountInputMode,
    amountOf,
    currencyAffix,
    isNumberInput,
    numberInputText,
    readNumber,
    stepOf,
} from '@halogenhq/core/number-input';
import type { FormDataConvertible } from '@inertiajs/core';
import { stepBy, stepFromKey } from '@ui-sdk/core/number';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
import { useHasAffixActions } from '@/components/fields/form-actions';
import PasswordBox from '@/components/fields/password-box.vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import TextInputAffixes from '@/components/fields/text-input-affixes.vue';
import { useTypedText } from '@/components/fields/use-typed-text';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupInput } from '@/components/ui/input-group';
import { useFormattingLocale } from '@/lib/format';

// A number input reads what is typed in the page's formatting locale, as "1,5" in Vietnamese, and writes a JSON number,
// or the text as typed when the locale can't read it, which the server refuses as a field error. A money mask groups
// with its own separators whatever the locale. A password always starts empty, since the record never sends it.
const { component, value, id, ariaDescribedBy, error, disabled } = defineProps<ControlProps<TextInput>>();
const emit = defineEmits<ControlEmits>();

const locale = useFormattingLocale();
const money = computed(() => (component.mask && 'money' in component.mask ? component.mask.money : undefined));
const shape = computed(() => (component.mask && 'pattern' in component.mask ? component.mask.pattern : undefined));
const isNumber = computed(() => isNumberInput(component));
// A number in the page's locale is a spinbutton on a text input, as WAI-ARIA's pattern has it; a money mask's fixed
// separators keep a plain text box.
const spins = computed(() => isNumber.value && !money.value);
const isPassword = computed(() => component.type === 'password');
const symbol = computed(() => (component.currency ? currencyAffix(locale.value, component.currency) : undefined));
const copies = computed(() => !!component.copyable && !isPassword.value);
const offersTags = computed(() => !!component.mergeTags?.length);
const tags = computed(() => (offersTags.value && !disabled && !component.readOnly ? component.mergeTags : undefined));
const listId = computed(() => (component.datalist?.length ? `${id}-suggestions` : undefined));
const width = computed(() => fieldWidth(component));
const labelInside = useLabelInside(() => component);
const hasActions = useHasAffixActions(
    () => component.prefixActions,
    () => component.suffixActions,
);

const show = (written: FormDataConvertible) => numberInputText(written, locale.value, component);
const number = useTypedText(
    () => value,
    show,
    () => component.currency,
);
const text = computed(() => (value == null ? '' : String(amountOf(value, component))));
const shown = computed(() =>
    isNumber.value ? number.text.value : isPassword.value ? (typeof value === 'string' ? value : '') : text.value,
);

const hasBox = computed(
    () =>
        labelInside.value ||
        !!(symbol.value || component.prefix || component.suffix || component.prefixIcon || component.suffixIcon) ||
        copies.value ||
        offersTags.value ||
        hasActions.value,
);

const control = computed(() => ({
    id,
    type: isNumber.value ? 'text' : (component.type ?? 'text'),
    disabled,
    readOnly: component.readOnly ?? undefined,
    placeholder: component.placeholder ?? undefined,
    maxlength: component.maxLength ?? undefined,
    minlength: component.minLength ?? undefined,
    pattern: component.pattern ?? undefined,
    inputmode: amountInputMode(component) ?? component.inputMode ?? (isNumber.value ? ('decimal' as const) : undefined),
    list: listId.value,
    role: spins.value ? 'spinbutton' : undefined,
    'aria-valuenow': spins.value && typeof value === 'number' ? amountOf(value, component) : undefined,
    'aria-valuemin': spins.value ? amountOf(component.minValue, component) : undefined,
    'aria-valuemax': spins.value ? amountOf(component.maxValue, component) : undefined,
    autocapitalize: component.autocapitalize ?? undefined,
    autocomplete: component.autocomplete ?? (isPassword.value ? 'new-password' : undefined),
    'aria-invalid': !!error,
    'aria-describedby': ariaDescribedBy,
}));

function type(typed: string) {
    if (!isNumber.value) {
        return emit('change', textValue(component, shape.value ? formatPattern(typed, shape.value) : typed));
    }
    const next = readNumber(typed, locale.value, component);
    number.write(typed, next);
    emit('change', next);
}

function onKeydown(event: KeyboardEvent) {
    // Up and Down step the number, while Left, Right, Home and End stay the caret's.
    const move = spins.value && !component.readOnly ? stepFromKey(event, { arrows: 'vertical' }) : null;
    if (!move?.direction) return;
    event.preventDefault();
    const { minValue, maxValue } = component;
    // Text whose digits a number would round, or that isn't one, stays as it is.
    const from = typeof value === 'string' ? readNumber(value) : value;
    if (typeof from === 'string') return;
    const range = { min: minValue ?? -Infinity, max: maxValue ?? Infinity, step: stepOf(component) };
    const next = stepBy(typeof from === 'number' ? from : (minValue ?? 0), move, range);
    number.write(show(next), next);
    emit('change', next);
}

function onBlur() {
    if (money.value || component.currency) number.write(show(value), value);
    emit('blur');
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading v-if="!labelInside" :id="id" :component="component" />
        <PasswordBox
            v-if="isPassword && component.revealable"
            :value="shown"
            :name="component.name"
            :required="component.required"
            :control="control"
            :class="width"
            @value-change="type"
            @blur="onBlur"
        >
            <TextInputAffixes :id="id" :component="component" :label-inside="labelInside" :symbol="symbol" />
        </PasswordBox>
        <!-- A disabled group is inactive as a whole, its prefix and suffix included. -->
        <InputGroup v-else-if="hasBox" :aria-disabled="disabled || undefined" :class="width">
            <InputGroupInput
                v-bind="control"
                :name="component.name"
                :value="shown"
                :required="component.required"
                @value-change="type"
                @keydown="onKeydown"
                @blur="onBlur"
            />
            <TextInputAffixes
                :id="id"
                :component="component"
                :label-inside="labelInside"
                :symbol="symbol"
                :copied="copies ? text : undefined"
                :tags="tags"
            />
        </InputGroup>
        <Input
            v-else
            v-bind="control"
            :name="component.name"
            :value="shown"
            :required="component.required"
            :class="width"
            @value-change="type"
            @keydown="onKeydown"
            @blur="onBlur"
        />
        <datalist v-if="listId" :id="listId">
            <option v-for="suggestion in component.datalist" :key="suggestion" :value="suggestion" />
        </datalist>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
