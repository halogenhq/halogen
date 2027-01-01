<script setup lang="ts">
import {
    canAddRule,
    canNest,
    isOr,
    newRule,
    type Group,
    type OrGroups,
    type Rule,
    replaceItem,
    itemKey,
} from '@halogenhq/core/query-builder';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { changeAndFocus, type Context } from './items';
import OrEditor from './or-editor.vue';
import RuleEditor from './rule-editor.vue';
import { Button } from '@/components/patterns/button';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

const { group, depth, context } = defineProps<{ group: Group; depth: number; context: Context }>();
const emit = defineEmits<{ change: [group: Group] }>();

const t = useTranslator();
const builder = computed(() => context.builder);
const first = computed(() => builder.value.constraints[0]);
const full = computed(() => !canAddRule(builder.value, context.root));
const nests = computed(() => canNest(builder.value, depth) && !group.some(isOr));

const list = useTemplateRef('list');
const addRule = useTemplateRef<ComponentPublicInstance>('addRule');

const change = (next: Group) => emit('change', replaceItem(group, next));

function add(item: Rule | OrGroups) {
    void changeAndFocus(
        () => change([...group, item]),
        () => list.value,
        group.length,
    );
}

function replace(index: number, item: Rule | OrGroups | null) {
    if (item) return change(group.map((current, at) => (at === index ? replaceItem(current, item) : current)));
    const rest = group.filter((_, at) => at !== index);
    void changeAndFocus(
        () => change(rest),
        () => list.value,
        index,
        () => elementOf(addRule.value),
    );
}
</script>

<template>
    <div ref="list" class="flex flex-col gap-2">
        <template v-for="(item, index) in group" :key="itemKey(item)">
            <OrEditor
                v-if="isOr(item)"
                :groups="item"
                :depth="depth"
                :context="context"
                @change="(next) => replace(index, next)"
            />
            <RuleEditor
                v-else
                :rule="item"
                :constraints="builder.constraints"
                @change="(next) => replace(index, next)"
            />
        </template>
        <div v-if="first" class="flex flex-wrap items-center gap-2">
            <Button
                ref="addRule"
                type="button"
                variant="outline"
                size="sm"
                :disabled="full"
                @click="add(newRule(first))"
            >
                {{ t('table.filters.query_builder.add_rule') }}
            </Button>
            <Button
                v-if="nests"
                type="button"
                variant="ghost"
                size="sm"
                :disabled="full"
                @click="add({ or: [[newRule(first)]] })"
            >
                {{ t('table.filters.query_builder.add_or') }}
            </Button>
            <span v-if="full" class="text-sm text-muted-foreground">
                {{ t('table.filters.query_builder.max_rules', { count: builder.maxRules }) }}
            </span>
        </div>
    </div>
</template>
