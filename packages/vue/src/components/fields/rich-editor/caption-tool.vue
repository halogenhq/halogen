<script setup lang="ts">
import { captionImage } from '@halogenhq/core/rich-editor';
import { ToolbarButton } from '@ui-sdk/vue/toolbar';
import { toolClass } from '@/components/fields/tool-button.vue';
import { useTranslator } from '@/lib/i18n';
import { useTools } from './tools';

const t = useTranslator();
const tools = useTools();
</script>

<template>
    <ToolbarButton :class="toolClass" @mousedown.prevent @click="captionImage(tools.editor)">
        {{ t('forms.fields.editor.caption') }}
    </ToolbarButton>
</template>
