<script setup lang="ts">
import {
    chosenSummary,
    EMPTY_OPTION,
    placeholder,
    searchesServer,
    toList,
    VIRTUALIZE_THRESHOLD,
    type FilterOf,
    type FilterOption,
} from '@halogenhq/core/filters';
import { useAsyncOptions } from '@ui-sdk/vue/async-options';
import { ComboboxTrigger as BareTrigger, type ComboboxQueryChangeReason } from '@ui-sdk/vue/combobox';
import { computed, ref, shallowRef, useId, useTemplateRef, type ComponentPublicInstance } from 'vue';
import FilterOptionItem from './filter-option.vue';
import VirtualOptions from './virtual-options.vue';
import type { FilterEmits, FilterProps, FilterSlots } from '@/components/filters/filter-select';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import PopupSearch from '@/components/patterns/popup-search.vue';
import SelectButton from '@/components/patterns/select.vue';
import { Combobox, ComboboxContent, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const {
    filter,
    value,
    labels: given,
    optionsUrl,
    labelId,
    options,
    popup,
} = defineProps<FilterProps<FilterOf<'SelectFilter'>> & { options: FilterOption[] }>();
const emit = defineEmits<FilterEmits>();
defineSlots<FilterSlots>();

const DEBOUNCE_MS = 200;

const t = useTranslator();
const announcement = useListAnnouncement();
const multiple = computed(() => filter.multiple === true);
const remote = computed(() => searchesServer(filter));
const preloaded = computed(() => filter.options !== undefined);
const sheet = useIsBelow('sm');

const { state: found, setQuery: search } = useAsyncOptions<FilterOption>(
    (text, { signal }) =>
        getJson<FilterOption[]>(`${optionsUrl}/filters/${encodeURIComponent(filter.name)}/options`, {
            params: text === '' ? {} : { search: text },
            signal,
        }),
    // A preloaded filter's first options are the page's, which the server needn't find again.
    { debounce: DEBOUNCE_MS, minLength: preloaded.value ? 1 : 0 },
);

const query = ref('');
const button = useTemplateRef<ComponentPublicInstance>('button');
const anchor = computed(() => elementOf(button.value));
const summaryId = useId();

const withAll = (choices: FilterOption[]) =>
    multiple.value ? choices : [{ value: '', label: placeholder(filter, t) }, ...choices];
const items = computed(() => {
    if (!remote.value) return withAll(options);
    if (query.value !== '') return found.value.items;
    return withAll([...options.filter((option) => option.value === EMPTY_OPTION), ...found.value.items]);
});
const virtual = computed(() => items.value.length > VIRTUALIZE_THRESHOLD);
const rows = useTemplateRef<InstanceType<typeof VirtualOptions>>('rows');

const chosen = computed(() => toList(value));
// The server names a choice once the list is filtered by it, and a popup's Apply may wait until then.
const picked = shallowRef<Record<string, string>>({});
const labels = computed<Record<string, string>>(() => ({ ...picked.value, ...given }));

const labelOf = (key: string) => items.value.find((item) => item.value === key)?.label ?? labels.value[key] ?? key;

function change(next: string | string[] | null) {
    const kept = next?.length ? next : undefined;
    if (!multiple.value && kept === value) return;
    picked.value = Object.fromEntries(toList(kept).map((key) => [key, labelOf(key)]));
    emit('change', kept);
}

const message = computed(() => {
    if (found.value.status === 'loading') return t('forms.fields.select.searching');
    return found.value.status === 'error' ? t('forms.fields.select.failed') : t('forms.fields.select.empty');
});
// Beside "All" or what an earlier search found.
const noted = computed(
    () =>
        remote.value &&
        items.value.length > 0 &&
        (found.value.status === 'error' ||
            (found.value.status === 'loading' && found.value.items.length === 0 && !preloaded.value)),
);

// The search field is the popup's, so it starts empty at each opening, and the focus goes back to the button.
const searchProps = computed(() => ({
    items: items.value,
    emptyItems: remote.value && preloaded.value ? withAll(options) : undefined,
    filter: remote.value ? (false as const) : undefined,
    status: remote.value ? found.value.status : undefined,
    itemToLabel: (key: string) => labels.value[key] ?? key,
    presentation: sheet.value ? ('sheet' as const) : ('popover' as const),
    query: query.value,
    defaultOpen: popup?.defaultOpen,
}));

function changeQuery(text: string, details: { reason: ComboboxQueryChangeReason }) {
    query.value = text;
    if (remote.value && details.reason === 'input-change') search(text);
}

function changeOpen(open: boolean) {
    popup?.onOpenChange?.(open);
    if (!open) return;
    query.value = '';
    if (remote.value) search('');
}

function finishOpen(open: boolean) {
    if (!open) anchor.value?.focus();
    popup?.onOpenChangeComplete?.(open);
}
</script>

<template>
    <Combobox
        v-bind="searchProps"
        :announcement="announcement"
        :multiple="multiple"
        :value="multiple ? chosen : (chosen[0] ?? '')"
        @value-change="change"
        @query-change="changeQuery"
        @open-change="changeOpen"
        @open-change-complete="finishOpen"
        @highlight="(_: unknown, { index }: { index: number }) => rows?.reveal(index)"
    >
        <BareTrigger v-if="popup" ref="button" :aria-label="popup.label">
            <template #render="{ props }"><slot name="trigger" :props="props" /></template>
        </BareTrigger>
        <!-- A button named by the filter's label above and by what it keeps, which it shows. -->
        <ComboboxTrigger v-else ref="button" :aria-labelledby="`${labelId} ${summaryId}`">
            <template #render="{ props, children }">
                <SelectButton v-bind="props" :class="cn(value === undefined && 'text-muted-foreground')">
                    <component :is="children" />
                </SelectButton>
            </template>
            <span :id="summaryId" class="truncate">{{ chosenSummary(filter, value, labels, t) }}</span>
        </ComboboxTrigger>
        <ComboboxContent
            :anchor="anchor"
            :class="
                cn(
                    'responsive-dialog data-[presentation=sheet]:h-dvh data-[presentation=popover]:max-h-[max(var(--available-height),12rem)]',
                    popup && 'w-72',
                )
            "
        >
            <PopupSearch
                :autofocus="!sheet"
                :label="t('table.filters.search', { label: filter.label })"
                :placeholder="t('table.filters.search', { label: filter.label })"
            />
            <ComboboxEmpty>{{ message }}</ComboboxEmpty>
            <VirtualOptions v-if="virtual" ref="rows" :multiple="multiple" />
            <ComboboxList v-else v-slot="{ state }" class="group-data-[presentation=sheet]/combobox-content:max-h-none">
                <FilterOptionItem
                    v-for="choice in state.items as FilterOption[]"
                    :key="choice.value"
                    :choice="choice"
                    :multiple="multiple"
                />
            </ComboboxList>
            <ComboboxNote v-if="noted">{{ message }}</ComboboxNote>
        </ComboboxContent>
    </Combobox>
</template>
