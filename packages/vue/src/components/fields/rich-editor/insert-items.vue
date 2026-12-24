<script setup lang="ts">
import { insertMergeTag, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
import Icon from '@/components/icon.vue';
import { DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { useTools } from './tools';

defineProps<{ tool: 'customBlocks' | 'mergeTags' }>();
const t = useTranslator();
const tools = useTools();
</script>

<template>
    <DropdownMenuGroup>
        <DropdownMenuLabel>{{ t(RICH_TEXT_TOOLS[tool].label) }}</DropdownMenuLabel>
        <template v-if="tool === 'customBlocks'">
            <DropdownMenuItem v-for="block in tools.blocks" :key="block.id" @select="tools.insertBlock(block)">
                <Icon v-if="block.icon" :name="block.icon" aria-hidden="true" />
                {{ block.label }}
            </DropdownMenuItem>
        </template>
        <template v-else>
            <DropdownMenuItem
                v-for="tag in tools.mergeTags"
                :key="tag.name"
                @select="insertMergeTag(tools.editor, tag)"
            >
                {{ tag.label }}
            </DropdownMenuItem>
        </template>
    </DropdownMenuGroup>
</template>
