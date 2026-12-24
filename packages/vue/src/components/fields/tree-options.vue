<script setup lang="ts">
import { CheckIcon, ChevronRightIcon } from '@lucide/vue';
import { TreeGroup, TreeItem, TreeItemIndicator, TreeItemLabel, type TreeItemData } from '@ui-sdk/vue/tree';

defineProps<{ items: TreeItemData[] }>();
</script>

<template>
    <TreeItem
        v-for="item in items"
        :key="item.value"
        :value="item.value"
        class="outline-none [&:focus-visible>[data-slot=tree-label]]:bg-accent"
    >
        <TreeItemLabel class="group/label flex items-center gap-1 rounded-md px-2 py-1.5 text-sm hover:bg-accent">
            <TreeItemIndicator v-if="item.children" class="text-muted-foreground data-expanded:rotate-90">
                <ChevronRightIcon class="size-4 rtl:-scale-x-100" />
            </TreeItemIndicator>
            <span v-else class="size-4 shrink-0" />
            {{ item.label }}
            <CheckIcon aria-hidden="true" class="ms-auto hidden size-4 group-data-[selected]/label:block" />
        </TreeItemLabel>
        <TreeGroup v-if="item.children" class="ps-4">
            <TreeOptions :items="item.children" />
        </TreeGroup>
    </TreeItem>
</template>
