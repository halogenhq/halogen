<script lang="ts">
import type { ResponsiveCount } from '@halogenhq/core';
import type { FormFiles } from '@halogenhq/core/upload';

// Those that a bare `columns(2)` gives a form, as many of two as keep 14rem each.
const FORM_COLUMNS: ResponsiveCount = { default: 1, md: 2 };
</script>

<script setup lang="ts">
import type { FormStore, OptionLabels } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed, provide, watchPostEffect, type Component } from 'vue';
import { LABELS_INSIDE } from '@/components/fields/field-label';
import { FORM_STORE } from '@/components/fields/form-actions';
import { preload } from '@/components/form/form-chunks';
import type { FormContext } from '@/components/form/form-field';
import FormBody from '@/components/form/form-items/form-body.vue';
import FormContents from '@/components/form/form-items/form-contents.vue';
import { provideHostForm } from '@/lib/use-form-context';
import { useFormSelector } from '@/lib/use-form-store';
import { useKept } from '@/lib/use-kept';

// A conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
// validate it. A layout hides while its conditions hide it or every one of its components hides. Each part follows what
// it shows of the store alone, so a change draws the fields it reaches and nothing around them.
const {
    store,
    resourceUrl,
    optionsUrl,
    optionLabels = {},
    entryUrls = {},
    columns = FORM_COLUMNS,
    recordKey,
    files,
    labelLinks,
    row,
} = defineProps<{
    store: FormStore;
    // The rich editor loads its mentions and blocks under it.
    resourceUrl: string;
    // The selects whose options the server finds ask for them under it: an action's URL for its modal's, and
    // `resourceUrl` otherwise.
    optionsUrl?: string;
    // The records that the relationship fields have chosen, by field.
    optionLabels?: OptionLabels;
    // By the entry's name.
    entryUrls?: Record<string, string>;
    // `FORM_COLUMNS` for components without a form's schema, as an action's modal.
    columns?: ResponsiveCount;
    // A relationship select that ignores the record being edited leaves it out.
    recordKey?: string;
    // A form without it, such as a relation manager's, can't upload.
    files?: FormFiles;
    // Lists the form's sections above its components, with a link to each.
    tableOfContents?: boolean;
    // A page's form shows its components in cards: its sections are cards, and the components between them sit in a
    // card of their own.
    fillsPage?: boolean;
    // Focused in place of the schema's `autofocus` field, as the field the user was in before the bundle ran.
    autofocus?: string;
    // A link at the end of a field's label line, by the field's name. It follows the field in the tab order.
    labelLinks?: Record<string, Component>;
    // One row that wraps instead of the form's grid, each field as wide as its control, as a page header's filters.
    row?: boolean;
}>();

const components = useFormSelector(store, (form) => form.components);
const operation = useFormSelector(store, (form) => form.operation);
const given = useKept(() => ({
    resourceUrl,
    optionsUrl: optionsUrl ?? resourceUrl,
    optionLabels,
    entryUrls,
    columns: gridColumns(columns),
    recordKey,
    files,
}));
const context = computed<FormContext>(() => ({
    ...given.value,
    store,
    operation: operation.value,
    labelLinks,
}));

watchPostEffect(() => void preload(components.value, operation.value));

provide(FORM_STORE, store);
provideHostForm(store);
provide(LABELS_INSIDE, row);
</script>

<template>
    <div v-if="tableOfContents" class="@container/form">
        <div class="flex flex-col gap-3 sm:gap-5">
            <FormContents :store="store" />
            <FormBody :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
        </div>
    </div>
    <FormBody v-else :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
</template>
