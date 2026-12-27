<script setup lang="ts">
import { ALT_TEXT_PROMPT } from '@halogenhq/core/rich-editor';
import { ToolbarButton } from '@ui-sdk/vue/toolbar';
import { toolClass } from '@/components/fields/tool-button.vue';
import { useTranslator } from '@/lib/i18n';
import { useTools } from './tools';

const t = useTranslator();
const tools = useTools();
</script>

<template>
    <ToolbarButton
        aria-haspopup="dialog"
        :class="toolClass"
        @mousedown.prevent
        @click="(event: MouseEvent) => tools.ask(ALT_TEXT_PROMPT, event.currentTarget as HTMLElement)"
    >
        {{ t('forms.fields.editor.alt_text') }}
    </ToolbarButton>
</template>
