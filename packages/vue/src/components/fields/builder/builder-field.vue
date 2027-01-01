<script setup lang="ts">
import { errorId, initialValues, shownFields, type BuilderBlock, type FormValues } from '@halogenhq/core';
import { foldsTogether, listAbilities, blockType, itemsOf, type Fold } from '@halogenhq/core/list-fields';
import { PlusIcon } from '@lucide/vue';
import { computed, mergeProps, shallowRef, useId, useTemplateRef } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import ItemButton from '@/components/fields/item-button.vue';
import {
    AddButton,
    FoldButtons,
    ItemList,
    ListItem,
    useItemKeys,
    useListEdits,
    type ListFieldProps,
} from '@/components/fields/item-list';
import { SortableInstructions } from '@/components/fields/sortable';
import { SharedTips } from '@/components/patterns/tip';
import { FieldError, FieldSet } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';
import BlockItem from './block-item.vue';
import BlockPicker from './block-picker.vue';

// `type` is the block type's name, and `data` the values of its fields.
type Block = { type?: string; data?: FormValues };

// A block's fields evaluate their conditions over its `data`, and show the server's errors under their path, such as
// `content.1.data.title`. A block of a type that the builder doesn't declare shows no fields.
const { component, context, disabled } = defineProps<ListFieldProps<'Builder'>>();
const { store } = context;
const t = useTranslator();
const instructions = useId();
const root = useTemplateRef('root');
const fold = shallowRef<Fold>();

const types = useFormSelector(store, (form) => itemsOf(form, component.name).map(blockType));
const count = computed(() => types.value.length);
const { keys, initial } = useItemKeys(store, () => component.name);
const editing = shallowRef<ReadonlySet<string>>(new Set());
const blockAt = (index: number) => component.blocks.find(({ name }) => name === types.value[index]);
const offered = (block: BuilderBlock) =>
    block.maxItems == null || types.value.filter((type) => type === block.name).length < block.maxItems;
const can = computed(() => {
    const abilities = listAbilities(
        component,
        disabled,
        component.maxItems != null && count.value >= component.maxItems,
    );
    return { ...abilities, add: abilities.add && component.blocks.some(offered) };
});
const edit = useListEdits<Block>(store, () => component, keys, root);
const showForm = (key: string) => (editing.value = new Set([...editing.value, key]));

// The block's form shows at once.
function add(index: number, block: BuilderBlock) {
    const data = initialValues(shownFields(block.children, context.operation));
    showForm(edit.insert(index, { type: block.name, data }));
}

function clone(index: number) {
    edit.insert(index + 1, structuredClone(itemsOf(store.getSnapshot(), component.name)[index] as Block));
}

const addLabel = computed(() => component.addActionLabel ?? t('forms.fields.repeater.add', { label: component.label }));
function headingOf(index: number) {
    const label = blockAt(index)?.label ?? types.value[index];
    return t('forms.fields.builder.item', { label, position: index + 1 });
}
function canClone(index: number) {
    const block = blockAt(index);
    return can.value.clone && !!block && offered(block);
}
</script>

<template>
    <FieldSet :data-invalid="!!error" class="min-w-0">
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <div
            ref="root"
            tabindex="-1"
            role="group"
            :aria-labelledby="`${id}-legend`"
            class="grid grid-cols-1 gap-3 outline-none"
        >
            <FoldButtons v-if="foldsTogether(component, count)" @fold="(next) => (fold = next)" />
            <SharedTips v-if="count > 0">
                <ItemList
                    v-slot="{ index, itemKey, sortable }"
                    :keys="keys"
                    :reorderable="can.reorder"
                    class="grid grid-cols-1 gap-3"
                    @reorder="edit.reorder"
                >
                    <ListItem :value="itemKey" :sortable="sortable">
                        <BlockItem
                            :id="`${id}.${index}`"
                            :component="component"
                            :context="context"
                            :block="blockAt(index)"
                            :index="index"
                            :heading="headingOf(index)"
                            :item-key="itemKey"
                            :instructions="sortable ? instructions : undefined"
                            :collapsed="!!component.collapsed && initial.has(itemKey)"
                            :fold="fold"
                            :editing="editing.has(itemKey)"
                            :editable="!disabled"
                            :can="{ ...can, clone: canClone(index) }"
                            :edit="edit"
                            @edit="showForm(itemKey)"
                            @clone="clone(index)"
                        />
                        <div
                            v-if="can.add && component.addBetween && index < count - 1"
                            class="flex justify-center pt-3"
                        >
                            <BlockPicker
                                :component="component"
                                :offered="offered"
                                @pick="(block) => add(index + 1, block)"
                            >
                                <template #trigger="{ props }">
                                    <ItemButton
                                        v-bind="props"
                                        :label="t('forms.fields.repeater.add_between', { label: headingOf(index) })"
                                    >
                                        <PlusIcon aria-hidden="true" />
                                    </ItemButton>
                                </template>
                            </BlockPicker>
                        </div>
                    </ListItem>
                </ItemList>
            </SharedTips>
            <BlockPicker v-if="can.add" :component="component" :offered="offered" @pick="(block) => add(count, block)">
                <template #trigger="{ props }">
                    <AddButton v-bind="count === 0 ? mergeProps(props, { id }) : props">{{ addLabel }}</AddButton>
                </template>
            </BlockPicker>
        </div>
        <SortableInstructions v-if="can.reorder" :id="instructions" />
        <FieldHelperText :id="id" :component="component" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
