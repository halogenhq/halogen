<script setup lang="ts">
import { colorLabel } from '@halogenhq/core/rich-editor';
import {
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
} from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { useTools } from './tools';

const t = useTranslator();
const tools = useTools();

function paint(color: string) {
    const chain = tools.editor.chain().focus();
    (color ? chain.setTextColor(color) : chain.unsetTextColor()).run();
}
</script>

<template>
    <DropdownMenuGroup>
        <DropdownMenuLabel>{{ t('forms.fields.editor.text_color') }}</DropdownMenuLabel>
        <DropdownMenuRadioGroup :value="tools.color" @value-change="paint">
            <DropdownMenuRadioItem value="" close-on-select>
                <span aria-hidden="true" class="size-3 rounded-full border border-border bg-foreground" />
                {{ t('forms.fields.editor.remove_color') }}
            </DropdownMenuRadioItem>
            <DropdownMenuRadioItem
                v-for="option in tools.colors"
                :key="option.name"
                :value="option.name"
                close-on-select
            >
                <span
                    aria-hidden="true"
                    class="size-3 rounded-full"
                    :style="{ background: `light-dark(${option.color}, ${option.darkColor})` }"
                />
                {{ colorLabel(option, t) }}
            </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
    </DropdownMenuGroup>
</template>
