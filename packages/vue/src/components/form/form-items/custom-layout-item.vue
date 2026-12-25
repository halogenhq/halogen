<script setup lang="ts">
import { shownComponents, type CustomLayout } from '@halogenhq/core';
import { isHidden } from '@halogenhq/core/form-layout';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import CustomLayoutView from '@/components/layouts/custom-layout.vue';
import { useFormSelector } from '@/lib/use-form-store';
import GridItems from './grid-items.vue';

const { component, context } = defineProps<{ component: CustomLayout; context: FormContext }>();
const { store } = context;
const hidden = useFormSelector(store, (_, shown) => isHidden(component, shown, context.operation));
// Each component it holds is a slot of its own, in a grid of one column.
const children = computed(() => shownComponents(component.children, context.operation));
const COLUMNS = gridColumns({});
</script>

<template>
    <div :hidden="hidden" class="min-w-0">
        <CustomLayoutView :component="component" :components="children">
            <template #child="{ child }">
                <GridItems :components="[child]" :columns="COLUMNS" :context="context" />
            </template>
        </CustomLayoutView>
    </div>
</template>
