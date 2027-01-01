<script lang="ts">
import type { Alignment } from '@halogenhq/core';
import { ENTRY_LABEL } from '@halogenhq/core/value-look';

// A value lies in a flex box, which `items-*` aligns, and its text lines, which `text-*` aligns.
const ALIGNMENTS: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};
</script>

<script setup lang="ts">
import {
    isCustomEntry,
    isSafeUrl,
    peekUrl,
    type CustomEntry,
    type EntryAction,
    type EntryComponent,
} from '@halogenhq/core';
import { computed } from 'vue';
import EntryContent from './entry-content.vue';
import EntryLink from './entry-link.vue';
import EntryRow from './entry-row.vue';
import type { EntrySchema } from '@/components/entries/repeatable-entry';
import { CopyButton } from '@/components/entries/text-entry';
import FallbackLocale from '@/components/patterns/fallback-locale.vue';
import Peek from '@/components/peek.vue';
import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';

// An entry has no control and no value in a form store. An inline label keeps a column of one width, which keeps the
// values of an infolist's inline entries in line; a tooltip's trigger is the value's link, or a button around it.
const {
    component,
    value,
    url,
    values,
    nested,
    fallback,
    idPrefix = '',
} = defineProps<{
    component: EntryComponent | CustomEntry;
    value: unknown;
    // As the server gave the entry on this record.
    url?: string;
    // What holds the entry's value, as the record or an item, where a progress entry finds its own maximum.
    values?: Readonly<Record<string, unknown>>;
    // Whether the entry sits inside a card, where a repeatable entry's items are rows rather than cards of their own.
    nested?: boolean;
    // The locale that a translatable entry's value came from, where the page's content locale has none.
    fallback?: string;
    // Starts the ids of an entry in a list's item, such as `speakers.0.`.
    idPrefix?: string;
}>();
const slots = defineSlots<{
    // Only an infolist renders a repeatable entry's children.
    schema?: (scope: EntrySchema) => unknown;
    // Only a record's View page runs a suffix action.
    suffixAction?: (scope: EntryAction) => unknown;
}>();

const labelId = computed(() => `${idPrefix}${component.name}-label`);
const href = computed(() => (url && isSafeUrl(url) ? url : undefined));
const newTab = computed(() => !!component.openUrlInNewTab);
const content = computed(() => ({
    component,
    value,
    values,
    nested,
    linked: !!href.value || !!component.tooltip,
}));
const opensFiles = computed(
    () => component.component === 'FileEntry' || ('openable' in component && component.openable === true),
);
const holdsControl = computed(
    () =>
        !!href.value ||
        !!component.tooltip ||
        opensFiles.value ||
        ('html' in component && !!component.html) ||
        ('phone' in component && !!component.phone),
);
const copyable = computed(() => !isCustomEntry(component) && 'copyable' in component && !!component.copyable);
const suffix = () =>
    slots.suffixAction && !isCustomEntry(component) && component.suffixAction?.state
        ? component.suffixAction
        : undefined;
</script>

<template>
    <!-- An inline label sits beside the value once their grid is `sm` wide, as one of a form does. It keeps its column,
        level with the value's first line. -->
    <Field
        role="group"
        :aria-labelledby="labelId"
        :class="cn('gap-1', component.inlineLabel && '@sm:flex-row @sm:gap-2')"
    >
        <FieldTitle
            :id="labelId"
            :class="
                cn(
                    ENTRY_LABEL,
                    component.hiddenLabel && 'sr-only',
                    component.inlineLabel && '@sm:w-1/3! @sm:max-w-40 @sm:flex-none @sm:pt-0.5',
                )
            "
        >
            {{ component.label }}
        </FieldTitle>
        <div
            :class="
                cn(
                    'flex min-w-0 flex-1 flex-col gap-1',
                    (component.component === 'ImageEntry' || component.component === 'ColorEntry') && '@container',
                    component.alignment && ALIGNMENTS[component.alignment],
                )
            "
        >
            <EntryRow :beside="copyable || !!suffix() || !!fallback" :fills="component.component === 'CodeEntry'">
                <Peek :url="values && peekUrl(values, component.name)" :label="component.label" :beside="holdsControl">
                    <!-- A tooltip shows on hover and on focus of its trigger, which it describes: the value's link, or a
                        button. -->
                    <Tooltip v-if="component.tooltip">
                        <TooltipTrigger
                            :class="href ? undefined : 'relative block min-w-0 hit-area cursor-default text-start'"
                        >
                            <!-- A button can't hold the files' own. -->
                            <template v-if="href || opensFiles" #render="{ props, children }">
                                <EntryLink v-if="href" :url="href" :new-tab="newTab" v-bind="props">
                                    <component :is="children" />
                                </EntryLink>
                                <div v-else v-bind="props"><component :is="children" /></div>
                            </template>
                            <EntryContent v-bind="content">
                                <template v-if="$slots.schema" #schema="scope">
                                    <slot name="schema" v-bind="scope" />
                                </template>
                            </EntryContent>
                        </TooltipTrigger>
                        <TooltipContent>{{ component.tooltip }}</TooltipContent>
                    </Tooltip>
                    <EntryLink v-else-if="href" :url="href" :new-tab="newTab">
                        <EntryContent v-bind="content">
                            <template v-if="$slots.schema" #schema="scope">
                                <slot name="schema" v-bind="scope" />
                            </template>
                        </EntryContent>
                    </EntryLink>
                    <EntryContent v-else v-bind="content">
                        <template v-if="$slots.schema" #schema="scope"><slot name="schema" v-bind="scope" /></template>
                    </EntryContent>
                </Peek>
                <template #beside>
                    <FallbackLocale v-if="fallback" :locale="fallback" />
                    <CopyButton v-if="copyable" :label="component.label" :value="value" />
                    <slot v-if="suffix()" name="suffixAction" v-bind="suffix()!" />
                </template>
            </EntryRow>
            <FieldDescription v-if="component.helperText">{{ component.helperText }}</FieldDescription>
        </div>
    </Field>
</template>
