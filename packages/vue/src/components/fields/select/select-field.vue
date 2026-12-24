<script setup lang="ts">
import { errorId, type OptionLabels, type Select, type SelectOption } from '@halogenhq/core';
import { toKey, toKeys, toList } from '@halogenhq/core/choices';
import { codeName, codeOptions } from '@halogenhq/core/codes';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps, FieldValue } from '@/components/fields/props';
import type { Choice } from '@/components/fields/select-parts';
import { RelationshipMultiple, RelationshipSingle, type Related } from '@/components/fields/select-relationship';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { useLanguage, useTranslator } from '@/lib/i18n';
import PlainMultiple from './plain-multiple.vue';
import PlainSingle from './plain-single.vue';
import SearchableMultiple from './searchable-multiple.vue';
import SearchableSingle from './searchable-single.vue';
import { useDependentOptions } from './use-dependent-options';

// `null` stands for no choice, and a multiple select writes `[]` once it is cleared.
const {
    component,
    value,
    id,
    ariaDescribedBy,
    error,
    disabled,
    path,
    optionsUrl,
    parentValue = undefined,
    parentLabel,
    recordKey,
} = defineProps<
    ControlProps<Select> & {
        // The field's path in the form's schema, which its option searches name it by: its name, or in a list's
        // items, a path such as `sections.story.post_id`, which every item shares.
        path?: string;
        // The URL of the form's owner, such as a resource or an action, under which a relationship or dependent
        // select loads its options.
        optionsUrl: string;
        // Names the records that the value starts with, which the edit page preloads.
        optionLabel?: OptionLabels[string];
        // The value that a dependent select's options depend on, or the list of those that its `optionsFrom` names.
        parentValue?: FieldValue;
        // The first of those fields' label.
        parentLabel?: string;
        // Goes with the searches of a relationship select that ignores the record being edited.
        recordKey?: string;
    }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const language = useLanguage();

// A relationship select's records, and a search-results select's options, come from the server as the user types.
const remote = computed(() => !!component.relationship || !!component.searchResults);
const fieldUrl = computed(() => `${optionsUrl}/fields/${encodeURIComponent(path ?? component.name)}`);
const url = computed(() => `${fieldUrl.value}/options`);
// A boolean select sends `true` and `false` rather than their keys.
const change = (next: FormDataConvertible) =>
    emit('change', component.boolean && typeof next === 'string' ? next === 'true' : next);

const parents = computed(() => (typeof component.optionsFrom === 'string' ? toKey(parentValue) : toKeys(parentValue)));
const dependent = useDependentOptions(
    () => (component.optionsFrom && !remote.value ? url.value : null),
    () => parents.value,
    () => value,
    change,
);
// A search for the options of other fields' values has nothing to find while one of them has none.
const searchesNothing = computed(() => remote.value && !!component.optionsFrom && parents.value === null);
const waiting = computed(() => searchesNothing.value && !disabled && !!parentLabel);

const codes = computed(() => component.optionsSource && codeOptions(component.optionsSource, language.value));
const ungrouped = computed<SelectOption[]>(() =>
    component.boolean
        ? [
              { value: 'true', label: t('values.true') },
              { value: 'false', label: t('values.false') },
          ]
        : (dependent.value?.options ?? codes.value?.preferred ?? component.options ?? []),
);
const optionGroups = computed(() =>
    codes.value ? [{ label: '', options: codes.value.others }] : (component.optionGroups ?? []),
);
const options = computed(() => [...ungrouped.value, ...optionGroups.value.flatMap((group) => group.options)]);
const groups = computed(() =>
    optionGroups.value.length === 0
        ? null
        : [
              ...(ungrouped.value.length > 0 ? [{ label: '', items: ungrouped.value }] : []),
              ...optionGroups.value.map((group) => ({ label: group.label, items: group.options })),
          ],
);

// Chips take the start of their box, and a prefix the place before it.
const hasAffixes = computed(
    () => !!(component.prefix || component.prefixIcon || component.suffix || component.suffixIcon),
);
const hasChips = computed(
    () => !!component.multiple && (remote.value || !!component.searchable || !!component.reorderable),
);
const isInside = useLabelInside(() => component);
const labelInside = computed(() => isInside.value && !hasAffixes.value && !hasChips.value);

function labelOf(key: string) {
    const option = options.value.find((option) => option.value === key);
    if (option) return option.label;
    const source = component.optionsSource;
    return source ? codeName(source.kind, key, language.value, source.codes) : key;
}

const placeholder = computed(() => {
    if (waiting.value) return t('forms.fields.select.waiting', { label: parentLabel! });
    return component.placeholder ?? (disabled || component.readOnly ? '—' : t('forms.fields.select.placeholder'));
});

const choice = computed<Choice>(() => ({
    name: component.name,
    id,
    options: options.value,
    groups: groups.value,
    codes: !!codes.value,
    label: labelOf,
    disabledOptions: component.disabledOptions ?? [],
    maxItems: component.maxItems ?? null,
    reorderable: !!component.reorderable && !component.relationship,
    required: component.required,
    clearable: !!component.nullable && !component.required && !component.withoutSelectablePlaceholder,
    disabled: disabled || !!dependent.value?.loading || searchesNothing.value,
    readOnly: !!component.readOnly,
    placeholder: placeholder.value,
    waiting: waiting.value,
    invalid: !!error,
    describedBy: ariaDescribedBy,
    labelInside: labelInside.value ? component.label : undefined,
    affixes: component,
    messages: {
        loading: t('forms.fields.select.searching'),
        failed: t('forms.fields.select.failed'),
        empty: component.emptyMessage ?? t('forms.fields.select.empty'),
    },
    side: component.position ?? undefined,
}));

// Until its options first load, a dependent select shows no choice rather than the bare value.
const shown = computed(() => (dependent.value && !dependent.value.loaded ? null : value));

const related = computed<Related>(() => {
    const { relationship, optionsFrom, typeModals } = component;
    const held = parents.value;
    const editable = !disabled && !component.readOnly;
    // A polymorphic relation's record select opens the modals of the type that its type field holds.
    const kind = typeModals && typeof held === 'string' ? held : null;
    const modals = typeModals ? (kind === null ? undefined : typeModals[kind]) : component;
    return {
        url: url.value,
        preload: !!relationship?.preload,
        params: {
            ...(relationship?.ignoreRecord && recordKey !== undefined ? { record: recordKey } : {}),
            ...(remote.value && optionsFrom && held !== null ? { parent: held } : {}),
        },
        debounce: component.searchDebounce ?? undefined,
        optionForm: {
            url: `${fieldUrl.value}/option-form`,
            query: kind === null ? '' : `?${new URLSearchParams({ parent: kind }).toString()}`,
            create: !!modals?.createOptionForm && editable,
            edit: !!modals?.editOptionForm && editable,
            label: component.label,
            titleAttribute: relationship?.titleAttribute,
        },
        table: {
            url: `${fieldUrl.value}/table`,
            show: !!modals?.tableSelect && editable,
            label: component.label,
        },
    };
});
// The options that were found and the labels that they gave are of the values that they were searched for.
const search = computed(() => JSON.stringify(related.value.params));

// Its chips are what the user orders, which a select without a search doesn't draw.
const listControl = computed(() =>
    component.searchable || choice.value.reorderable ? SearchableMultiple : PlainMultiple,
);
const singleControl = computed(() => (component.searchable ? SearchableSingle : PlainSingle));
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading v-if="!labelInside" :id="id" :component="component" />
        <RelationshipMultiple
            v-if="remote && component.multiple"
            :key="search"
            :choice="choice"
            :value="toList(shown)"
            :labels="Array.isArray(optionLabel) ? optionLabel : []"
            :related="related"
            @change="change"
            @blur="emit('blur')"
        />
        <RelationshipSingle
            v-else-if="remote"
            :key="search"
            :choice="choice"
            :value="toKey(shown)"
            :label="typeof optionLabel === 'string' ? optionLabel : undefined"
            :related="related"
            @change="change"
            @blur="emit('blur')"
        />
        <component
            :is="listControl"
            v-else-if="component.multiple"
            :choice="choice"
            :value="toList(shown)"
            @change="change"
            @blur="emit('blur')"
        />
        <component
            :is="singleControl"
            v-else
            :choice="choice"
            :value="toKey(shown)"
            @change="change"
            @blur="emit('blur')"
        />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldDescription v-if="dependent?.failed" role="alert">
            {{ t('forms.fields.select.failed') }}
        </FieldDescription>
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
