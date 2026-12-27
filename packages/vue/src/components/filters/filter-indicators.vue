<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The filter behind a chip, which shows only on some visits.
const QuickFilter = lazyPart(() => import('@/components/filters/quick-filter.vue'));
</script>

<script setup lang="ts">
import type { Filter, FilterForm, FilterIndicator, FilterValue } from '@halogenhq/core';
import {
    formFilterRecord,
    indicatorOf,
    isBuiltinFilter,
    isCustomFilter,
    isOnOff,
    type FilterLabels,
} from '@halogenhq/core/filters';
import { focusList } from '@halogenhq/core/table';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
import AddFilterMenu from '@/components/filters/add-filter-menu.vue';
import { Button } from '@/components/patterns/button';
import { FilterChips, type FilterChip } from '@/components/patterns/filter-button';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';

// A chip opens its filter, which applies as it changes, and its button removes it. A custom filter's indicator that
// names a field of its form clears that field alone, and one that isn't removable has no button.
const {
    filters,
    values,
    labels,
    forms,
    indicators = {},
    promoted = [],
    optionsUrl,
} = defineProps<{
    filters: Filter[];
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    // What the filters' forms hold, by filter name.
    forms?: Record<string, FilterForm>;
    // The chips that the server gives a custom filter's input, by filter name.
    indicators?: Record<string, FilterIndicator[]>;
    // The filters that say so beside the search already, where the list has room for them.
    promoted?: Filter[];
    optionsUrl: string;
}>();
const emit = defineEmits<{ change: [name: string, value: FilterValue | undefined]; reset: [] }>();

type Said = Pick<FilterChip, 'label' | 'onRemove'>;
type Chip = FilterChip & { filter: Filter; place: number; isAdded: boolean };

const t = useTranslator();
// The chip whose filter is open, which stays while it is, though the filter keeps nothing yet, or no longer.
const open = shallowRef<{ filter: string; chip: number; added: boolean } | null>(null);
// The filter whose first value is on its way to the list, whose chip waits for it.
const sent = ref<string | null>(null);
watch(
    () => values,
    (now) => {
        if (sent.value !== null && now[sent.value] !== undefined) sent.value = null;
    },
);

const addMenu = useTemplateRef<InstanceType<typeof AddFilterMenu>>('addMenu');
// A chip that leaves as its filter closes gives the focus to the button that added it.
async function close(filter: string) {
    open.value = null;
    await nextTick();
    if (values[filter] === undefined && sent.value !== filter) addMenu.value?.focus();
}

const clearing = (name: string, field?: string | null) => () => {
    if (!field) return emit('change', name, undefined);
    const { [field]: _, ...rest } = formFilterRecord(values[name]);
    emit('change', name, Object.keys(rest).length ? rest : undefined);
};

function said(filter: Filter): Said[] {
    if (values[filter.name] === undefined) return [];
    const own = indicators[filter.name];
    if (own?.length)
        return own.map(({ label, removable, field }) => ({
            label,
            onRemove: removable ? clearing(filter.name, field) : null,
        }));
    const label = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
    return [{ label, onRemove: clearing(filter.name) }];
}

// A filter whose chips say more than its button does keeps them.
const isShownAbove = (filter: Filter) => promoted.includes(filter) && !indicators[filter.name]?.length;

const chips = computed(() =>
    filters.flatMap((filter): Chip[] => {
        const shown = said(filter).map((chip, place) => ({ ...chip, place }));
        const opened = open.value?.filter === filter.name ? open.value : null;
        const held = opened?.chip ?? (sent.value === filter.name ? 0 : -1);
        if (held >= shown.length) shown.push({ label: filter.label, place: held });
        return shown.map((chip) => ({
            ...chip,
            key: `${filter.name}-${chip.place}`,
            class: isShownAbove(filter) ? '@3xl/list:hidden' : undefined,
            filter,
            isAdded: opened?.added ?? false,
        }));
    }),
);

const addable = computed(() =>
    filters.filter(
        (filter) =>
            values[filter.name] === undefined &&
            open.value?.filter !== filter.name &&
            sent.value !== filter.name &&
            (isBuiltinFilter(filter) || isCustomFilter(filter)),
    ),
);

function add(name: string) {
    if (filters.some((filter) => filter.name === name && isOnOff(filter))) emit('change', name, '1');
    else open.value = { filter: name, chip: 0, added: true };
}

function change({ name }: Filter, value: FilterValue | undefined) {
    sent.value = value !== undefined && values[name] === undefined ? name : null;
    emit('change', name, value);
}

function reset(event: MouseEvent) {
    focusList((event.currentTarget as HTMLElement).closest<HTMLElement>('[data-halogen-table]'));
    emit('reset');
}
</script>

<template>
    <FilterChips
        v-if="chips.length"
        :chips="chips"
        :class="chips.every((chip) => chip.class) ? '@3xl/list:hidden' : undefined"
    >
        <template #editor="{ chip }">
            <PartSuspense v-if="!isOnOff(chip.filter)">
                <QuickFilter
                    :filter="chip.filter"
                    :value="values[chip.filter.name]"
                    :labels="labels[chip.filter.name] ?? {}"
                    :form="forms?.[chip.filter.name]"
                    :options-url="optionsUrl"
                    :label="chip.label"
                    :default-open="chip.isAdded"
                    @change="(value) => change(chip.filter, value)"
                    @open-change="
                        (opens) => opens && (open = { filter: chip.filter.name, chip: chip.place, added: false })
                    "
                    @open-change-complete="(opens) => !opens && close(chip.filter.name)"
                >
                    <template #trigger="{ props }">
                        <Button variant="ghost" size="xs" class="-ms-1.5 min-w-0 px-1.5 font-normal" v-bind="props">
                            <span class="truncate">{{ chip.label }}</span>
                        </Button>
                    </template>
                </QuickFilter>
                <template #fallback>
                    <Button variant="ghost" size="xs" class="-ms-1.5 min-w-0 px-1.5 font-normal" disabled>
                        <span class="truncate">{{ chip.label }}</span>
                    </Button>
                </template>
            </PartSuspense>
        </template>
        <AddFilterMenu
            v-if="addable.length > 0"
            ref="addMenu"
            :filters="addable"
            :moves-focus="(filter) => !isOnOff(filter)"
            @add="add"
        >
            <template #trigger="{ props, children }">
                <Button variant="ghost" size="xs" class="text-muted-foreground pointer-coarse:h-9" v-bind="props">
                    <component :is="children" />
                </Button>
            </template>
        </AddFilterMenu>
        <Button variant="link" size="sm" class="h-6 px-1 pointer-coarse:h-9" @click="reset">
            {{ t('table.filters.reset') }}
        </Button>
    </FilterChips>
</template>
