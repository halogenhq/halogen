<script setup lang="ts">
import { defaultLayout, type SortLevel, type TableDensity } from '@halogenhq/core';
import { defaultLevels, levelParam, showsDays, sortChoices } from '@halogenhq/core/table';
import { computed, useId } from 'vue';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { ColumnManager } from '@/components/table/column-manager';
import ListLayoutSwitch from '@/components/table/list-layout-switch.vue';
import { PopoverTitle } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';
import LabelledSelect from './labelled-select.vue';
import type { DisplayProps } from './props';

// In a popover, or in a bottom sheet on a phone.
const { table, columns, sort, listLayout, group, columnManager, onSort, onGroup } = defineProps<DisplayProps>();
// The saved views' menu, on a phone.
defineSlots<{ viewsMenu?: () => unknown }>();
const t = useTranslator();
const density = useId();
const isSortable = computed(() => !showsDays(listLayout) && columns.some((column) => column.sortable));
// A sort of several levels that the headers made shows as a choice of its own.
const sorts = computed(() => sortChoices(columns, sort, defaultLevels(table), t, table.columns));
const levels = computed(() =>
    (table.groups ?? []).flatMap((spec) =>
        [false, true].map((descending): { level: SortLevel; label: string } => ({
            level: { name: spec.name, descending },
            label: t(descending ? 'table.sort.descending' : 'table.sort.ascending', { label: spec.label }),
        })),
    ),
);
const groups = computed(() => [
    { value: '', label: t('table.group.none') },
    ...levels.value.map(({ level, label }) => ({ value: levelParam(level), label })),
]);
const groupBy = (next: string) => onGroup(levels.value.find(({ level }) => levelParam(level) === next)?.level ?? null);
</script>

<template>
    <div class="flex flex-col gap-4">
        <PopoverTitle class="text-base font-medium">{{ t('table.display') }}</PopoverTitle>
        <div v-if="hasLayouts" class="@2xl/list:hidden">
            <ListLayoutSwitch :table="table" :layout="listLayout" @layout="onListLayout" />
        </div>
        <LabelledSelect
            v-if="isSortable"
            :label="t('table.sort.label')"
            :items="sorts.choices"
            :value="sorts.value"
            @update:value="(next) => onSort(next || undefined)"
        />
        <LabelledSelect
            v-if="table.groups?.length && !listLayout"
            :label="t('table.group.label')"
            :items="groups"
            :value="group ? levelParam(group) : ''"
            @update:value="groupBy"
        />
        <slot name="viewsMenu" />
        <template v-if="columnManager">
            <div v-if="listLayout !== 'board'" class="flex flex-col gap-2">
                <span :id="density" class="text-sm font-medium">{{ t('table.layout.density') }}</span>
                <Segmented
                    :aria-labelledby="density"
                    class="w-full"
                    :value="columnManager.layout.density"
                    @update:value="
                        (next: string) =>
                            columnManager!.onLayout({ ...columnManager!.layout, density: next as TableDensity })
                    "
                >
                    <Segment value="compact" class="flex-1">{{ t('table.layout.compact') }}</Segment>
                    <Segment value="comfortable" class="flex-1">{{ t('table.layout.comfortable') }}</Segment>
                </Segmented>
            </div>
            <ColumnManager
                v-bind="columnManager"
                :columns="table.columns"
                :default-layout="defaultLayout(table.columns, table.density ?? undefined)"
            />
        </template>
    </div>
</template>
