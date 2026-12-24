<script setup lang="ts">
import { errorId, type Builder, type BuilderBlock, type FormValues } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import type { ListAbilities } from '@halogenhq/core/list-fields';
import { PencilIcon } from '@lucide/vue';
import { computed } from 'vue';
import ItemButton from '@/components/fields/item-button.vue';
import { ItemActions, useItem, type ListEdits } from '@/components/fields/item-list';
import { RepeaterItem } from '@/components/fields/repeater';
import { SortableHandle } from '@/components/fields/sortable';
import type { FormContext } from '@/components/form/form-field';
import GridItems from '@/components/form/form-items/grid-items.vue';
import Icon from '@/components/icon.vue';
import { useTranslator } from '@/lib/i18n';
import { useItemContext } from '@/lib/use-item-context';

const { component, context, block, id, index, editing } = defineProps<{
    component: Builder;
    context: FormContext;
    // Nothing for a type that the builder doesn't declare.
    block?: BuilderBlock;
    id: string;
    index: number;
    count: number;
    heading: string;
    itemKey: string;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
    collapsed: boolean;
    // Shows the block's form rather than its preview.
    editing: boolean;
    editable: boolean;
    can: ListAbilities;
    edit: ListEdits<{ type?: string; data?: FormValues }>;
}>();
const emit = defineEmits<{ edit: []; clone: [] }>();
const t = useTranslator();

const { item, error, invalid } = useItem(
    context.store,
    () => component.name,
    () => index,
);
// A block that fails validation shows its form, where its errors are.
const previewing = computed(() => !!component.blockPreviews && !editing && !invalid.value);
const inner = useItemContext(
    () => context,
    item,
    () => ({
        idPrefix: `${id}.data.`,
        fieldPath: `${context.fieldPath ?? ''}${component.name}.${block?.name}.`,
        operation: previewing.value ? 'view' : context.operation,
    }),
);
</script>

<template>
    <RepeaterItem
        :heading="heading"
        :collapsible="!!component.collapsible"
        :collapsed="collapsed"
        :invalid="invalid"
        :error="error"
        :error-id="errorId(id)"
    >
        <template v-if="instructions" #handle>
            <SortableHandle :value="itemKey" :label="heading" :instructions="instructions" />
        </template>
        <template v-if="component.blockIcons && block?.icon" #icon>
            <Icon :name="block.icon" aria-hidden="true" class="size-4 text-muted-foreground" />
        </template>
        <template #actions>
            <ItemActions
                :index="index"
                :count="count"
                :heading="heading"
                :can="can"
                :confirm="!!component.requiresDeleteConfirmation"
                @move="(to) => edit.move(index, to)"
                @clone="emit('clone')"
                @remove="edit.remove(index, heading)"
            >
                <ItemButton
                    v-if="previewing && block && editable"
                    :label="t('forms.fields.builder.edit', { label: heading })"
                    @click="emit('edit')"
                >
                    <PencilIcon />
                </ItemButton>
            </ItemActions>
        </template>
        <GridItems
            v-if="block"
            :components="block.children"
            :columns="gridColumns(block.columns ?? {})"
            :context="inner"
        />
    </RepeaterItem>
</template>
