<script setup lang="ts">
import { typeMergeTag, type MergeTag } from '@halogenhq/core';
import { BracesIcon } from '@lucide/vue';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { InputGroupButton } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// Inserts a tag at the caret of the text input that `inputId` names, which takes the focus back to type on. Closed
// without a tag, the menu gives it to its button.
const { inputId, tags } = defineProps<{ inputId: string; tags: MergeTag[] }>();
const t = useTranslator();
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
const group = computed(() => elementOf(trigger.value)?.closest<HTMLElement>('[data-slot=input-group]'));
let inserted: HTMLInputElement | null = null;

function insert(tag: MergeTag) {
    const input = document.getElementById(inputId) as HTMLInputElement;
    typeMergeTag(input, tag);
    inserted = input;
}
</script>

<template>
    <DropdownMenu @open-change="(open: boolean) => open && (inserted = null)">
        <DropdownMenuTrigger ref="trigger">
            <template #render="{ props, children }">
                <InputGroupButton v-bind="props" size="icon-xs" :aria-label="t('forms.fields.editor.merge_tags')">
                    <component :is="children" />
                </InputGroupButton>
            </template>
            <BracesIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent
            :anchor="group ?? undefined"
            align="end"
            class="w-auto min-w-48"
            :final-focus="() => inserted ?? elementOf(trigger)"
        >
            <DropdownMenuGroup>
                <DropdownMenuItem v-for="tag in tags" :key="tag.name" @select="insert(tag)">
                    {{ tag.label }}
                </DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
