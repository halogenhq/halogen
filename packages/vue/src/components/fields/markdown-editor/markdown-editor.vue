<script lang="ts">
// The attached images' files, by token. They outlive the editor, as a tab that hides it unmounts it.
const previews = new Map<string, string>();
</script>

<script setup lang="ts">
import { errorId, type MarkdownEditor, type MarkdownEditorTool, type UploadTarget } from '@halogenhq/core';
import { markdownEdit, type Edit } from '@halogenhq/core/markdown-edit';
import { markdownImage } from '@halogenhq/core/rich-content';
import { matchesShortcut } from '@ui-sdk/core';
import { computed, ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import AttachmentStatus from '@/components/fields/attachment-status.vue';
import EditorToolbar from '@/components/fields/editor-toolbar.vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import ToolButton from '@/components/fields/tool-button.vue';
import { useAttachments } from '@/components/fields/use-attachments';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import MarkdownPreview from './markdown-preview.vue';
import { TOOLS } from './tools';

// The server stores the Markdown as written, so the preview sanitizes its HTML. An attached image goes in as
// `![name](token)`, which the save turns into the image's URL.
const { component, value, disabled, target, path, trackUpload } = defineProps<
    ControlProps<MarkdownEditor> & {
        target?: UploadTarget;
        // The field's name, or in a repeater's items, as `notes.body`.
        path?: string;
        trackUpload?: () => () => void;
    }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const text = computed(() => (value == null ? '' : String(value)));
const locked = computed(() => disabled || !!component.readOnly);
const tab = ref('write');
const box = useTemplateRef<ComponentPublicInstance>('box');
const picker = useTemplateRef('picker');
const textarea = () => elementOf(box.value) as HTMLTextAreaElement | null;
const write = (next: string) => emit('change', component.nullable && next === '' ? null : next);
const { attach, uploading, failure } = useAttachments(
    () => ({ target, field: path ?? component.name, maxSize: component.fileAttachmentsMaxSize, trackUpload }),
    insertImage,
);
const size = computed(() => ({
    minHeight: component.minHeight ?? undefined,
    maxHeight: component.maxHeight ?? undefined,
}));

// As typing would.
function edit(element: HTMLTextAreaElement, { from, to, insert, select }: Edit) {
    element.setSelectionRange(from, to);
    // Typing the change keeps it on the textarea's own undo stack, and fires its input event.
    if (!document.execCommand?.(insert === '' ? 'delete' : 'insertText', false, insert)) {
        element.setRangeText(insert, from, to);
        write(element.value);
    }
    element.setSelectionRange(...select);
}

function run(tool: MarkdownEditorTool) {
    const element = textarea();
    if (!element) return;
    if (tool === 'attachFiles') return picker.value?.click();
    element.focus();
    if (tool === 'undo' || tool === 'redo') return void document.execCommand?.(tool);
    edit(element, markdownEdit(element.value, element.selectionStart, element.selectionEnd, tool));
}

function insertImage(token: string, file: File) {
    previews.set(token, URL.createObjectURL(file));
    const element = textarea();
    if (!element) return;
    element.focus();
    const at = element.selectionEnd;
    const insert = `${at > 0 && element.value[at - 1] !== '\n' ? '\n' : ''}${markdownImage(file.name, token)}\n`;
    edit(element, { from: at, to: at, insert, select: [at + insert.length, at + insert.length] });
}

function onKeydown(event: KeyboardEvent) {
    const pressed = component.toolbarButtons.flat().find((tool) => {
        const { keys } = TOOLS[tool];
        // The textarea undoes and redoes by itself.
        return keys && tool !== 'undo' && tool !== 'redo' && matchesShortcut(event, keys);
    });
    if (!pressed) return;
    event.preventDefault();
    run(pressed);
}

function pick(event: Event) {
    const input = event.target as HTMLInputElement;
    void attach([...(input.files ?? [])]);
    input.value = '';
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <InputGroup class="h-auto">
            <Tabs
                :value="tab"
                class="w-full gap-0"
                @value-change="(next: string | null) => next !== null && (tab = next)"
            >
                <InputGroupAddon align="block-start" class="border-b">
                    <TabsList variant="line">
                        <TabsTrigger value="write">{{ t('forms.fields.editor.write') }}</TabsTrigger>
                        <TabsTrigger value="preview">{{ t('forms.fields.editor.preview') }}</TabsTrigger>
                    </TabsList>
                </InputGroupAddon>
                <TabsContent value="write" keep-mounted>
                    <InputGroupAddon v-if="!locked" align="block-start" class="border-b">
                        <EditorToolbar
                            :groups="component.toolbarButtons"
                            :label="t('forms.fields.editor.toolbar', { label: component.label })"
                        >
                            <template #tool="{ tool }">
                                <ToolButton
                                    v-if="tool !== 'attachFiles' || target"
                                    :label="t(TOOLS[tool].label)"
                                    :keys="TOOLS[tool].keys"
                                    @run="run(tool)"
                                >
                                    <component :is="TOOLS[tool].icon" aria-hidden="true" />
                                </ToolButton>
                            </template>
                        </EditorToolbar>
                    </InputGroupAddon>
                    <InputGroupTextarea
                        :id="id"
                        ref="box"
                        :name="component.name"
                        :required="component.required"
                        :disabled="disabled"
                        :readonly="component.readOnly ?? undefined"
                        :placeholder="component.placeholder ?? undefined"
                        :maxlength="component.maxLength ?? undefined"
                        :minlength="component.minLength ?? undefined"
                        :model-value="text"
                        :aria-invalid="!!error"
                        :aria-describedby="ariaDescribedBy"
                        spellcheck="true"
                        class="block min-h-40 w-full resize-y font-mono"
                        :style="size"
                        @update:model-value="(next: string | number | undefined) => write(String(next ?? ''))"
                        @keydown="onKeydown"
                        @blur="emit('blur')"
                    />
                </TabsContent>
                <TabsContent value="preview" class="min-h-40 overflow-y-auto px-2.5 py-2" :style="size">
                    <MarkdownPreview v-if="tab === 'preview'" :markdown="text" :previews="previews" />
                </TabsContent>
            </Tabs>
        </InputGroup>
        <input
            v-if="target"
            ref="picker"
            type="file"
            hidden
            tabindex="-1"
            multiple
            :accept="component.fileAttachmentsAcceptedFileTypes?.join(',') || 'image/*'"
            @change="pick"
        />
        <AttachmentStatus :uploading="uploading" :failure="failure" />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
