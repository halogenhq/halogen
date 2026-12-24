<script lang="ts">
import type { SelectOption } from '@halogenhq/core';
import type { TreeItemData } from '@ui-sdk/vue/tree';

// Each option goes under the one whose value is its `parent`.
export function nest(options: SelectOption[]): TreeItemData[] {
    const children = new Map<string | null, SelectOption[]>();
    for (const option of options) {
        const parent = option.parent ?? null;
        children.set(parent, [...(children.get(parent) ?? []), option]);
    }
    // Only what hangs from the root shows, so an option whose parent is missing leaves with its own children.
    const under = (parent: string | null): TreeItemData[] =>
        (children.get(parent) ?? []).map((option) => {
            const nested = under(option.value);
            return nested.length > 0
                ? { value: option.value, label: option.label, children: nested }
                : { value: option.value, label: option.label };
        });
    return under(null);
}

function branches(items: TreeItemData[]): string[] {
    return items.flatMap((item) => (item.children ? [item.value, ...branches(item.children)] : []));
}

// They start expanded, so that the chosen option shows.
function ancestors(options: SelectOption[], value: string | null): string[] {
    const parents = new Map(options.map((option) => [option.value, option.parent ?? null]));
    const above: string[] = [];
    let parent = value === null ? null : (parents.get(value) ?? null);
    while (parent !== null && !above.includes(parent)) {
        above.push(parent);
        parent = parents.get(parent) ?? null;
    }
    return above;
}
</script>

<script setup lang="ts">
import { errorId, type TreeSelect } from '@halogenhq/core';
import { ChevronDownIcon } from '@lucide/vue';
import { Tree } from '@ui-sdk/vue/tree';
import { computed, ref, useTemplateRef } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { ClearButton, toKey } from '@/components/fields/select-parts';
import TreeOptions from '@/components/fields/tree-options.vue';
import SelectButton from '@/components/patterns/select.vue';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// Loads the records as it mounts. A record whose parent the options leave out, such as the record being edited, is left
// out with everything under it.
const { component, value, disabled, optionsUrl, optionLabel, recordKey } = defineProps<
    ControlProps<TreeSelect> & {
        // The URL of the form's owner, under which the tree loads its records.
        optionsUrl: string;
        optionLabel?: string;
        // Goes with the load of a tree that ignores the record being edited.
        recordKey?: string;
    }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const box = useTemplateRef('box');
const open = ref(false);

const {
    data,
    error: loadError,
    loading,
} = useJson<unknown>(() => `${optionsUrl}/fields/${encodeURIComponent(component.name)}/options`, {
    params: () => (component.relationship.ignoreRecord && recordKey !== undefined ? { record: recordKey } : undefined),
});
const options = computed(() => (Array.isArray(data.value) ? (data.value as SelectOption[]) : []));
const failed = computed(() => loadError.value !== undefined || (!loading.value && !Array.isArray(data.value)));
const items = computed(() => nest(options.value));

const chosen = computed(() => toKey(value));
const label = computed(() =>
    chosen.value === null
        ? (component.placeholder ?? (disabled ? '—' : t('forms.fields.select.placeholder')))
        : (options.value.find((option) => option.value === chosen.value)?.label ?? optionLabel ?? chosen.value),
);
const clearable = computed(() => component.nullable && !component.required && chosen.value !== null && !disabled);

function choose(next: string | string[] | null) {
    emit('change', next);
    open.value = false;
}

function clear() {
    emit('change', null);
    box.value?.querySelector<HTMLElement>('[aria-haspopup]')?.focus();
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <div ref="box" class="relative">
            <Popover v-model:open="open">
                <PopoverTrigger>
                    <template #render="{ props, children }">
                        <SelectButton
                            v-bind="props"
                            :id="id"
                            type="button"
                            :disabled="disabled"
                            :aria-invalid="!!error"
                            :aria-describedby="ariaDescribedBy"
                            class="max-md:text-base"
                            @blur="emit('blur')"
                        >
                            <component :is="children" />
                        </SelectButton>
                    </template>
                    <span :class="cn('truncate', chosen === null && 'text-muted-foreground', clearable && 'pe-8')">{{
                        label
                    }}</span>
                    <ChevronDownIcon v-if="!disabled" class="text-muted-foreground" />
                </PopoverTrigger>
                <PopoverContent align="start" class="max-h-80 w-(--anchor-width) overflow-y-auto p-1">
                    <p v-if="failed" class="p-2 text-sm">{{ t('forms.fields.select.failed') }}</p>
                    <p v-else-if="items.length === 0" class="p-2 text-sm text-muted-foreground">
                        {{ loading ? t('forms.fields.select.searching') : t('forms.fields.select.empty') }}
                    </p>
                    <Tree
                        v-else
                        :aria-label="component.label"
                        :items="items"
                        :value="chosen"
                        :default-expanded="component.expanded ? branches(items) : ancestors(options, chosen)"
                        :expand-on-press="false"
                        @value-change="choose"
                    >
                        <TreeOptions :items="items" />
                    </Tree>
                </PopoverContent>
            </Popover>
            <ClearButton v-if="clearable" @click="clear" />
        </div>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldDescription v-if="failed" role="alert">{{ t('forms.fields.select.failed') }}</FieldDescription>
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
