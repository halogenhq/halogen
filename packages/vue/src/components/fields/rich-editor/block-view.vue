<script setup lang="ts">
import { storedBlockPreview } from '@halogenhq/core/rich-content';
import type { CustomBlockOptions } from '@halogenhq/core/rich-editor';
import { PencilIcon, Trash2Icon } from '@lucide/vue';
import { nodeViewProps, NodeViewWrapper } from '@tiptap/vue-3';
import { computed, shallowRef, watch } from 'vue';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

const { node, extension, getPos, editor } = defineProps(nodeViewProps);
const t = useTranslator();
const options = computed(() => extension.options as CustomBlockOptions);
const id = computed(() => node.attrs.id as string);
const config = computed(() => node.attrs.config as Record<string, unknown>);
const stored = computed(() => JSON.stringify(config.value));
const block = computed(
    () => options.value.blocks.find((candidate) => candidate.id === id.value) ?? { id: id.value, label: id.value },
);
const preview = shallowRef<{ html?: string; failed?: boolean }>({});

watch(
    [() => options.value.url, id, stored],
    ([url, blockId, json], _, onCleanup) => {
        let current = true;
        onCleanup(() => (current = false));
        preview.value = {};
        storedBlockPreview(url, blockId, JSON.parse(json) as Record<string, unknown>).then(
            (html) => current && (preview.value = { html }),
            () => current && (preview.value = { failed: true }),
        );
    },
    { immediate: true },
);
</script>

<template>
    <NodeViewWrapper
        data-drag-handle=""
        class="my-2 rounded-lg border border-input bg-background"
        v-bind="{ contenteditable: 'false' }"
    >
        <div class="flex items-center gap-2 border-b border-input px-2 py-1 text-sm font-medium">
            <Icon
                v-if="'icon' in block && block.icon"
                :name="block.icon"
                aria-hidden="true"
                class="size-4 text-muted-foreground"
            />
            <span class="min-w-0 flex-1 truncate">{{ block.label }}</span>
            <template v-if="editor.isEditable">
                <NameTip :name="t('forms.fields.editor.edit_block', { label: block.label })">
                    <template #render="{ props, children }">
                        <Button
                            v-bind="props"
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            @click="options.edit({ block, config, pos: getPos() })"
                        >
                            <component :is="children" />
                        </Button>
                    </template>
                    <PencilIcon aria-hidden="true" />
                </NameTip>
                <NameTip :name="t('forms.fields.editor.delete_block', { label: block.label })">
                    <template #render="{ props, children }">
                        <Button v-bind="props" type="button" variant="ghost" size="icon-sm" @click="deleteNode()">
                            <component :is="children" />
                        </Button>
                    </template>
                    <Trash2Icon aria-hidden="true" />
                </NameTip>
            </template>
        </div>
        <div class="p-3">
            <!-- The application's own HTML, which its block renders and the server answers. -->
            <!-- eslint-disable-next-line vue/no-v-html -->
            <div v-if="preview.html !== undefined" v-html="preview.html" />
            <p v-else-if="preview.failed" role="alert" class="text-sm text-destructive">
                {{ t('forms.fields.editor.block_failed') }}
            </p>
            <Skeleton v-else class="h-16 w-full" />
        </div>
    </NodeViewWrapper>
</template>
