<script setup lang="ts">
import { errorId, trim, type CheckboxList, type CheckboxListOptions, type SelectOption } from '@halogenhq/core';
import { computed, ref } from 'vue';
import CheckboxOptions from '@/components/fields/checkbox-options.vue';
import { FieldHeading, FieldHelperText, LEGEND_ROW } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Button } from '@/components/patterns/button';
import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// A value that no option shows, such as a related record that the user can't see, stays in the list. A disabled option
// keeps its state, checked or not. A relationship's options, and a related value's for the record that `recordKey`
// names, load under the resource's URL.
const { component, value, id, error, disabled, optionsUrl, recordKey } = defineProps<
    ControlProps<CheckboxList> & { optionsUrl: string; recordKey?: string }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

// A relationship answers its records as options, and a related value the options of the record with their groups and the
// disabled ones.
const loads = computed(() => component.relationship !== undefined || component.recordOptions === true);
const loaded = useJson<SelectOption[] | CheckboxListOptions>(
    () => (loads.value ? `${optionsUrl}/fields/${encodeURIComponent(component.name)}/options` : null),
    { params: () => (component.recordOptions && recordKey !== undefined ? { record: recordKey } : undefined) },
);
const failed = computed(() => loads.value && loaded.error.value !== undefined);
const source = computed((): Partial<CheckboxListOptions> => {
    if (!loads.value) return component;
    const answer = loaded.data.value;
    return Array.isArray(answer) ? { options: answer } : (answer ?? {});
});

const search = ref('');
const query = computed(() => trim(search.value).toLocaleLowerCase());
const matches = (options: SelectOption[]) =>
    query.value ? options.filter((option) => option.label.toLocaleLowerCase().includes(query.value)) : options;
const options = computed(() => matches(source.value.options ?? []));
const groups = computed(() =>
    (source.value.optionGroups ?? [])
        .map((group) => ({ ...group, options: matches(group.options) }))
        .filter((group) => group.options.length > 0),
);
const shown = computed(() => [...options.value, ...groups.value.flatMap((group) => group.options)]);
const disabledOptions = computed(() => new Set(source.value.disabledOptions));
const checked = computed(() => (Array.isArray(value) ? value.map(String) : []));
const enabled = computed(() =>
    shown.value.filter((option) => !disabledOptions.value.has(option.value)).map((option) => option.value),
);
const allChecked = computed(
    () => enabled.value.length > 0 && enabled.value.every((key) => checked.value.includes(key)),
);
const selectsAll = computed(() => !!component.bulkToggleable && enabled.value.length > 0 && component.maxItems == null);

const check = (key: string, on: boolean) => {
    const others = checked.value.filter((other) => other !== key);
    emit('change', on ? [...others, key] : others);
};
const checkAll = () =>
    emit(
        'change',
        allChecked.value
            ? checked.value.filter((key) => !enabled.value.includes(key))
            : [...checked.value, ...enabled.value.filter((key) => !checked.value.includes(key))],
    );

const list = computed(() => ({ component, id, checked: checked.value, disabledOptions: disabledOptions.value }));
</script>

<template>
    <FieldSet
        :data-invalid="!!error"
        :class="cn(selectsAll && [LEGEND_ROW, 'justify-between [&>:not(legend,button)]:basis-full'])"
    >
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <Button
            v-if="selectsAll"
            type="button"
            variant="link"
            size="sm"
            class="-my-1.5 px-0"
            :disabled="disabled"
            @click="checkAll"
        >
            {{ allChecked ? t('forms.fields.checkbox_list.deselect_all') : t('forms.fields.checkbox_list.select_all') }}
        </Button>
        <Input
            v-if="component.searchable"
            v-model="search"
            type="search"
            :placeholder="t('forms.fields.select.search')"
            :aria-label="t('forms.fields.checkbox_list.search', { label: component.label })"
            :aria-controls="`${id}-options`"
            :disabled="disabled"
        />
        <div
            :id="`${id}-options`"
            role="group"
            :aria-labelledby="`${id}-legend`"
            :aria-describedby="ariaDescribedBy"
            class="flex flex-col gap-4"
        >
            <CheckboxOptions
                v-if="options.length > 0"
                v-bind="list"
                :options="options"
                :from="0"
                :invalid="!!error"
                :disabled="disabled"
                @check="check"
                @blur="emit('blur')"
            />
            <div v-for="(group, index) in groups" :key="index" class="flex flex-col gap-2">
                <p :id="`${id}-group-${index}`" class="text-sm font-medium text-muted-foreground">{{ group.label }}</p>
                <CheckboxOptions
                    v-bind="list"
                    :options="group.options"
                    :from="shown.indexOf(group.options[0])"
                    :invalid="!!error"
                    :disabled="disabled"
                    role="group"
                    :aria-labelledby="`${id}-group-${index}`"
                    @check="check"
                    @blur="emit('blur')"
                />
            </div>
        </div>
        <FieldDescription v-if="query && shown.length === 0" role="status">
            {{ t('forms.fields.checkbox_list.empty') }}
        </FieldDescription>
        <FieldDescription v-if="failed" role="alert">{{ t('forms.fields.select.failed') }}</FieldDescription>
        <FieldDescription v-else-if="loads && !loaded.loading.value && !query && shown.length === 0">
            {{ t('forms.fields.select.empty') }}
        </FieldDescription>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
