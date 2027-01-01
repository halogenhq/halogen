<script setup lang="ts">
import { canAddRule, newRule, type Group, type OrGroups, replaceItem, itemKey } from '@halogenhq/core/query-builder';
import { XIcon } from '@lucide/vue';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import GroupEditor from './group-editor.vue';
import { changeAndFocus, type Context } from './items';
import { Button } from '@/components/patterns/button';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// Any of the groups must hold, each one level deeper. A new one starts with a rule to fill in.
const { groups, depth, context } = defineProps<{ groups: OrGroups; depth: number; context: Context }>();
const emit = defineEmits<{ change: [groups: OrGroups | null] }>();

const t = useTranslator();
const full = computed(() => !canAddRule(context.builder, context.root));
const list = useTemplateRef('list');
const addAlternative = useTemplateRef<ComponentPublicInstance>('addAlternative');

function replace(index: number, group: Group) {
    emit('change', { or: groups.or.map((current, at) => (at === index ? replaceItem(current, group) : current)) });
}

function remove(index: number) {
    const rest = groups.or.filter((_, at) => at !== index);
    if (rest.length === 0) return emit('change', null);
    void changeAndFocus(
        () => emit('change', { or: rest }),
        () => list.value,
        index,
        () => elementOf(addAlternative.value),
    );
}

function add() {
    void changeAndFocus(
        () => emit('change', { or: [...groups.or, [newRule(context.builder.constraints[0])]] }),
        () => list.value,
        groups.or.length,
    );
}
</script>

<template>
    <div ref="list" data-query-item="" class="flex flex-col gap-2 rounded-md border p-2">
        <div v-for="(group, index) in groups.or" :key="itemKey(group)" data-query-item="" class="flex flex-col gap-2">
            <span v-if="index > 0" class="text-xs font-medium text-muted-foreground uppercase">
                {{ t('table.filters.query_builder.or') }}
            </span>
            <div class="flex items-start gap-2 border-s-2 ps-2">
                <div class="min-w-0 flex-1">
                    <GroupEditor
                        :group="group"
                        :depth="depth + 1"
                        :context="context"
                        @change="(next: Group) => replace(index, next)"
                    />
                </div>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    :aria-label="t('table.filters.query_builder.remove_group')"
                    @click="remove(index)"
                >
                    <XIcon />
                </Button>
            </div>
        </div>
        <div class="flex flex-wrap gap-2">
            <Button ref="addAlternative" type="button" variant="ghost" size="sm" :disabled="full" @click="add">
                {{ t('table.filters.query_builder.add_alternative') }}
            </Button>
            <Button type="button" variant="ghost" size="sm" @click="$emit('change', null)">
                {{ t('table.filters.query_builder.remove_groups') }}
            </Button>
        </div>
    </div>
</template>
