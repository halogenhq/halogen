<script setup lang="ts">
import { modalWidth } from '@halogenhq/core';
import { defersFilters } from '@halogenhq/core/filters';
import { XIcon } from '@lucide/vue';
import { ref } from 'vue';
import FiltersHeading from '@/components/filters/filters-heading.vue';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/patterns/button';
import { FilterButton } from '@/components/patterns/filter-button';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogClose, DialogTitle } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';

// On a phone the filters open in a bottom sheet whatever the layout.
defineProps<FiltersProps>();

const t = useTranslator();
const open = ref(false);
</script>

<template>
    <ResponsiveDialog v-model:open="open">
        <FilterButton :count="Object.keys(values).length" aria-haspopup="dialog" @click="open = true" />
        <ResponsiveDialogContent :show-close-button="false" :class="modalWidth(table.filtersFormWidth, 'lg')">
            <FiltersHeading :values="values" @reset="onReset">
                <DialogTitle>{{ t('table.filters.label') }}</DialogTitle>
                <template #close>
                    <DialogClose :aria-label="t('layout.close')">
                        <template #render="{ props, children }">
                            <Button variant="ghost" size="icon-sm" class="-me-1" v-bind="props">
                                <component :is="children" />
                            </Button>
                        </template>
                        <XIcon aria-hidden="true" />
                    </DialogClose>
                </template>
            </FiltersHeading>
            <FiltersForm
                :table="table"
                :values="values"
                :labels="labels"
                :forms="forms"
                :options-url="optionsUrl"
                :deferred="defersFilters(table, 'modal')"
                :body="DIALOG_BODY"
                @apply="onApply"
                @applied="open = false"
            />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
