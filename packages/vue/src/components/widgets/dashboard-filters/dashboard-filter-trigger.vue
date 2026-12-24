<script setup lang="ts">
import { computed, ref } from 'vue';
import FiltersForm from './filters-form.vue';
import { visit, type DashboardFiltersProps } from './props';
import { Button } from '@/components/patterns/button';
import { FilterButton } from '@/components/patterns/filter-button';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { applied } from '@/components/widgets/dashboard-filters-loading';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

// The filters behind a button, in a popover or a phone's sheet, which closes once they apply.
const props = defineProps<DashboardFiltersProps>();

const t = useTranslator();
const phone = useIsBelow('sm');
const open = ref(false);
const active = computed(() => Object.keys(applied(props.values)).length);

function reset() {
    visit(props.dashboard, {});
    open.value = false;
}
</script>

<template>
    <div class="flex min-w-0 flex-col gap-2">
        <Popover v-model:open="open" :presentation="phone ? 'sheet' : 'popover'">
            <PopoverTrigger>
                <template #render="{ props: trigger }">
                    <FilterButton v-bind="trigger" :count="active" class="self-start" />
                </template>
            </PopoverTrigger>
            <PopoverContent align="start" class="responsive-dialog w-80 max-w-(--available-width) p-4">
                <div class="flex items-center justify-between gap-2">
                    <PopoverTitle>{{ t('table.filters.label') }}</PopoverTitle>
                    <Button v-if="active > 0" variant="ghost" size="sm" @click="reset">
                        {{ t('table.filters.reset') }}
                    </Button>
                </div>
                <FiltersForm :key="JSON.stringify(values)" v-bind="props" @applied="open = false">
                    <Button type="submit" class="self-end">{{ t('widgets.filters.apply') }}</Button>
                </FiltersForm>
            </PopoverContent>
        </Popover>
    </div>
</template>
