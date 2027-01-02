<script setup lang="ts">
import { fieldUrl, errorId, type CheckboxList, type CheckboxListOptions, type SelectOption } from '@halogenhq/core';
import { findOptions, optionsNotice, toggleKeys, type OptionsNotice } from '@halogenhq/core/choices';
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
// names, load under the resource's URL. `notice` stands for the options that the form around the list found for it and
// that are none.
const { component, value, id, error, disabled, optionsUrl, recordKey, notice } = defineProps<
    ControlProps<CheckboxList> & { optionsUrl: string; recordKey?: string; notice?: OptionsNotice | null }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

// A relationship answers its records as options, and a related value the options of the record with their groups and the
// disabled ones.
const loads = computed(() => component.relationship !== undefined || component.recordOptions === true);
const loaded = useJson<SelectOption[] | CheckboxListOptions>(() =>
    loads.value ? fieldUrl(optionsUrl, component.name, 'options', recordKey) : null,
);
const source = computed((): Partial<CheckboxListOptions> => {
    if (!loads.value) return component;
    const answer = loaded.data.value;
    return Array.isArray(answer) ? { options: answer } : (answer ?? {});
});

const missing = computed(() => {
    if (notice || !loads.value) return notice;
    const { options = [], optionGroups = [] } = source.value;
    const offered = [...options, ...optionGroups.flatMap((group) => group.options)];
    return optionsNotice(
        { options: offered, loaded: !loaded.loading.value, failed: loaded.error.value !== undefined },
        t,
    );
});

const search = ref('');
const found = computed(() => findOptions(source.value, search.value, component.descriptions));
const shown = computed(() => [...found.value.options, ...found.value.optionGroups.flatMap((group) => group.options)]);
const disabledOptions = computed(() => new Set(source.value.disabledOptions));
const checked = computed(() => (Array.isArray(value) ? value.map(String) : []));
const enabled = (options: SelectOption[]) =>
    options.map((option) => option.value).filter((key) => !disabledOptions.value.has(key));
const selectsAll = (options: SelectOption[]) =>
    !!component.bulkToggleable && enabled(options).length > 0 && component.maxItems == null;
const selectAllLabel = (options: SelectOption[]) =>
    enabled(options).every((key) => checked.value.includes(key))
        ? t('forms.fields.checkbox_list.deselect_all')
        : t('forms.fields.checkbox_list.select_all');

const check = (key: string, on: boolean) => {
    const others = checked.value.filter((other) => other !== key);
    emit('change', on ? [...others, key] : others);
};
const checkAll = (options: SelectOption[]) => emit('change', toggleKeys(checked.value, enabled(options)));

const list = computed(() => ({ component, id, checked: checked.value, disabledOptions: disabledOptions.value }));
</script>

<template>
    <FieldSet
        :data-invalid="!!error"
        :class="cn(selectsAll(shown) && [LEGEND_ROW, 'justify-between [&>:not(legend,button)]:basis-full'])"
    >
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <Button
            v-if="selectsAll(shown)"
            type="button"
            variant="link"
            size="sm"
            class="-my-1.5 px-0"
            :disabled="disabled"
            @click="checkAll(shown)"
        >
            {{ selectAllLabel(shown) }}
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
            :class="cn('flex flex-col gap-4', shown.length === 0 && 'absolute')"
        >
            <CheckboxOptions
                v-if="found.options.length > 0"
                v-bind="list"
                :options="found.options"
                :from="0"
                :invalid="!!error"
                :disabled="disabled"
                @check="check"
                @blur="emit('blur')"
            />
            <div v-for="(group, index) in found.optionGroups" :key="index" class="flex flex-col gap-2">
                <div class="flex items-baseline justify-between gap-4">
                    <p :id="`${id}-group-${index}`" class="text-sm font-medium text-muted-foreground">
                        {{ group.label }}
                    </p>
                    <Button
                        v-if="selectsAll(group.options)"
                        :id="`${id}-group-${index}-all`"
                        type="button"
                        variant="link"
                        size="sm"
                        class="-my-1.5 px-0"
                        :aria-labelledby="`${id}-group-${index}-all ${id}-group-${index}`"
                        :disabled="disabled"
                        @click="checkAll(group.options)"
                    >
                        {{ selectAllLabel(group.options) }}
                    </Button>
                </div>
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
        <FieldDescription v-if="missing" :role="missing.role">{{ missing.text }}</FieldDescription>
        <FieldDescription v-else-if="search.trim() && shown.length === 0" role="status">
            {{ t('forms.fields.checkbox_list.empty') }}
        </FieldDescription>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
