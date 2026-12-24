<script setup lang="ts">
import { setLink } from '@halogenhq/core/rich-editor';
import type { Editor } from '@tiptap/vue-3';
import { createPopoverController } from '@ui-sdk/vue/popover';
import { ref, shallowRef, useId, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { body } from '@/lib/body';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// The link tool opens one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike. It holds
// a form, so it renders into the page's body, outside the form that holds the editor.
const { editor } = defineProps<{
    editor: Editor | undefined;
    // The cursor is in a link.
    active: boolean;
}>();
const t = useTranslator();
const id = useId();
const controller = createPopoverController();
const anchor = shallowRef<HTMLElement>();
const href = ref('');
const address = useTemplateRef<ComponentPublicInstance>('address');

// Opened from code rather than rendered open, so that the popover moves the focus to its address.
function open(from: HTMLElement) {
    anchor.value = from;
    href.value = (editor?.getAttributes('link').href as string | undefined) ?? '';
    void controller.open({ anchor: from });
}
function apply(next: string) {
    if (editor) setLink(editor, next);
    controller.close();
}
defineExpose({ open });
</script>

<template>
    <Popover :controller="controller" :container="body">
        <PopoverContent
            :aria-label="t('forms.fields.editor.link')"
            :initial-focus="() => elementOf(address)"
            :final-focus="anchor"
            align="start"
        >
            <form class="flex flex-col gap-2" @submit.prevent.stop="apply(href)">
                <Field>
                    <FieldLabel :for="id">{{ t('forms.fields.editor.link_url') }}</FieldLabel>
                    <Input
                        :id="id"
                        ref="address"
                        v-model="href"
                        type="url"
                        inputmode="url"
                        :placeholder="t('forms.fields.editor.link_placeholder')"
                        class="h-8"
                    />
                </Field>
                <div class="flex justify-end gap-2">
                    <Button v-if="active" type="button" variant="ghost" size="sm" @click="apply('')">
                        {{ t('forms.fields.editor.unlink') }}
                    </Button>
                    <Button type="submit" size="sm">{{ t('forms.fields.editor.apply') }}</Button>
                </div>
            </form>
        </PopoverContent>
    </Popover>
</template>
