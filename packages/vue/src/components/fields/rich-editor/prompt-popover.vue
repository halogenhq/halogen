<script setup lang="ts">
import type { EditorPrompt } from '@halogenhq/core/rich-editor';
import type { Editor } from '@tiptap/vue-3';
import { createPopoverController } from '@ui-sdk/vue/popover';
import { ref, shallowRef, useId, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { body } from '@/lib/body';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// The tools open one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike. It holds a
// form, so it renders into the page's body, outside the form that holds the editor.
const { editor } = defineProps<{ editor: Editor | undefined }>();
const t = useTranslator();
const id = useId();
const controller = createPopoverController();
const anchor = shallowRef<HTMLElement>();
const prompt = shallowRef<EditorPrompt>();
const text = ref('');
const isRemovable = ref(false);
const input = useTemplateRef<ComponentPublicInstance>('input');

// Opened from code rather than rendered open, so that the popover moves the focus to its text.
function open(asked: EditorPrompt, from: HTMLElement) {
    if (!editor) return;
    prompt.value = asked;
    anchor.value = from;
    text.value = asked.read(editor);
    isRemovable.value = !!asked.remove && text.value !== '';
    void controller.open({ anchor: from });
}
function apply(next: string) {
    if (editor) prompt.value?.write(editor, next);
    controller.close();
}
defineExpose({ open });
</script>

<template>
    <Popover :controller="controller" :container="body">
        <PopoverContent
            :aria-label="prompt && t(prompt.name)"
            :initial-focus="() => elementOf(input)"
            :final-focus="anchor"
            align="start"
        >
            <form v-if="prompt" class="flex flex-col gap-2" @submit.prevent.stop="apply(text)">
                <Field>
                    <FieldLabel :for="id">{{ t(prompt.label) }}</FieldLabel>
                    <Input
                        :id="id"
                        ref="input"
                        v-model="text"
                        :type="prompt.type"
                        :inputmode="prompt.type"
                        :placeholder="prompt.placeholder && t(prompt.placeholder)"
                        :aria-describedby="prompt.help && `${id}-help`"
                        class="h-8"
                    />
                    <FieldDescription v-if="prompt.help" :id="`${id}-help`">{{ t(prompt.help) }}</FieldDescription>
                </Field>
                <div class="flex justify-end gap-2">
                    <Button v-if="isRemovable" type="button" variant="ghost" size="sm" @click="apply('')">
                        {{ t(prompt.remove!) }}
                    </Button>
                    <Button type="submit" size="sm">{{ t('forms.fields.editor.apply') }}</Button>
                </div>
            </form>
        </PopoverContent>
    </Popover>
</template>
