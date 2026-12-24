<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The modal loads the form renderer, so it loads as it first opens.
const BlockDialog = lazyPart(() => import('./block-dialog.vue'));

// File Input holds no file of its own: each goes to the upload as it is chosen.
const NO_FILES: File[] = [];
</script>

<script setup lang="ts">
import { cspNonce, errorId, sameJson } from '@halogenhq/core';
import { editorUrl } from '@halogenhq/core/rich-content';
import {
    documentKey,
    editorAdapter,
    editorExtensions,
    editorTriggers,
    holds,
    imageSource,
    insertUpload,
    placeBlock,
    toContent,
    toolsOf,
    toValue,
    type BlockEdit,
    type CollaborationTarget,
} from '@halogenhq/core/rich-editor';
import type { AnyExtension } from '@tiptap/core';
import { EditorContent, type Editor } from '@tiptap/vue-3';
import { createFileInputController, FileInput } from '@ui-sdk/vue/file-input';
import { TriggerMenu } from '@ui-sdk/vue/trigger-menu';
import { computed, ref, shallowRef, useTemplateRef, watch } from 'vue';
import AttachmentStatus from '@/components/fields/attachment-status.vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits } from '@/components/fields/props';
import { useAttachments } from '@/components/fields/use-attachments';
import MentionList from '@/components/patterns/mention-list.vue';
import { useLiveFields } from '@/components/presence-avatars';
import PartSuspense from '@/components/suspense.vue';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { CustomBlockView } from './custom-block';
import EditorTools from './editor-tools.vue';
import FloatingToolbars from './floating-toolbars.vue';
import LinkPopover from './link-popover.vue';
import type { RichEditorProps } from './props';
import { provideTools } from './tools';
import { useCollaboration } from './use-collaboration';
import { useTiptap } from './use-tiptap';

// The server sanitizes whatever it receives. An attached image goes in with its token in `data-id`. A `collaborative`
// editor of a record's live form edits one document with the others there, which saving publishes; a save settles the
// images attached in it, whose paths and URLs then reach every open editor. A read-only or disabled editor joins no
// document, as the server lets no one join one that they can't write.
const {
    component,
    value,
    id,
    ariaDescribedBy,
    error,
    disabled,
    target,
    path,
    urls,
    trackUpload,
    resourceUrl,
    registered,
} = defineProps<RichEditorProps & { registered: AnyExtension[] }>();
const emit = defineEmits<ControlEmits>();
const panel = usePanel();
const auth = useAuth();
const t = useTranslator();
const live = useLiveFields();
const locked = computed(() => disabled || !!component.readOnly);
const serverUrl = computed(() => (resourceUrl ? editorUrl(resourceUrl, component.name) : ''));
const blockEdit = shallowRef<BlockEdit | null>(null);
const picker = createFileInputController();
const box = useTemplateRef('box');
const popover = useTemplateRef('popover');
// The value the editor wrote last, which a value from elsewhere, such as a reset, differs from.
let written = value;
// The editor whose shared document the form has read.
let taken: Editor | undefined;
let isMenuOpen = false;
const onMenu = (open: boolean) => (isMenuOpen = open);

// The document that the server refused to let the user join, whose field they then edit alone.
const refused = ref<string>();
// Only a field of the form itself, not one inside a list's item, has a document of its own. It starts from the saved
// value without the URLs that show its images, which expire while the draft lives on.
const shared = computed((): CollaborationTarget | null => {
    const { name } = component;
    const { broadcasting } = panel.value;
    if (!component.collaborative || locked.value || !live || !broadcasting || (path ?? name) !== name) return null;
    if (documentKey({ record: live.record, name }) === refused.value) return null;
    return { record: live.record, name, broadcasting, content: () => toContent(value) };
});

const settings = computed(() =>
    JSON.stringify({
        placeholder: component.placeholder ?? '',
        linkProtocols: component.linkProtocols ?? [],
        colors: component.textColors ?? [],
        resizableImages: !!component.resizableImages,
        expand: t('forms.fields.editor.details_expand'),
        collapse: t('forms.fields.editor.details_collapse'),
        url: serverUrl.value,
        blocks: component.customBlocks ?? [],
        mentions: !!component.mentions,
        mergeTags: component.mergeTags ?? [],
        collaborative: !!shared.value,
    }),
);
// Kept while the settings hold, since a collaborative editor starts again with other extensions.
const ownExtensions = computed(() =>
    editorExtensions(JSON.parse(settings.value), {
        registered,
        block: CustomBlockView,
        isMenuOpen: () => isMenuOpen,
        edit: (edit) => (blockEdit.value = edit),
        // The record's images, and this page's previews of uploads, by path or token.
        source: (id) => imageSource(id, urls),
    }),
);
const collaborating = useCollaboration(
    () => shared.value,
    () => ownExtensions.value,
    () => auth.value.user,
);
watch(collaborating, (state) => {
    if (state?.refused && shared.value) refused.value = documentKey(shared.value);
});
const bound = computed(() => collaborating.value?.extensions);
const extensions = computed(() => (bound.value ? [...ownExtensions.value, ...bound.value] : ownExtensions.value));
// A collaborative editor waits for its document, which holds the content, or until a refusal makes it a plain one.
const loading = computed(() => !!collaborating.value && (!collaborating.value.ready || collaborating.value.refused));

const attributes = computed(() => ({
    attributes: {
        id,
        // The group draws the focus and the invalid ring of the control in this slot.
        'data-slot': 'input-group-control',
        role: 'textbox',
        'aria-multiline': 'true',
        'aria-label': component.label,
        'aria-invalid': String(!!error),
        ...(disabled ? { 'aria-disabled': 'true' } : component.readOnly ? { 'aria-readonly': 'true' } : {}),
        ...(ariaDescribedBy ? { 'aria-describedby': ariaDescribedBy } : {}),
        class: 'rich-content editor-content editor-placeholder px-2.5 py-2 outline-none max-md:text-base/relaxed',
        // A locked editor reads as text, so its box holds what it shows and keeps no room to write more.
        style: [
            !locked.value && `min-height: ${component.minHeight ?? '10rem'};`,
            component.maxHeight && `max-height: ${component.maxHeight}; overflow-y: auto;`,
        ]
            .filter(Boolean)
            .join(' '),
    },
}));
const read = (editor: Editor) => toValue(editor, !!component.json, !!component.nullable);
const editor = useTiptap(
    () => ({
        extensions: extensions.value,
        // TipTap's own stylesheet, which the panel's `style-src-elem` takes only with its nonce.
        injectNonce: cspNonce,
        content: collaborating.value ? undefined : toContent(value, urls),
        editable: !locked.value && !loading.value,
        onUpdate: ({ editor: updated }) => {
            // Binding the document is an update of its own, which `takeDocument` compares with the form's value.
            if (loading.value || (collaborating.value && taken !== updated)) return;
            const next = read(updated as Editor);
            if (collaborating.value && sameJson(next, written)) return;
            written = next;
            emit('change', next);
        },
        onBlur: () => emit('blur'),
    }),
    () => attributes.value,
    // A collaborative editor starts again once its extensions load, whose document keeps the content. One that the
    // server refused starts again without them, from the value.
    () => (collaborating.value ? extensions.value : refused.value),
);
// Until the editor in hand is the one that started with the extensions that bind it, it has no toolbar.
const waiting = computed(
    () => loading.value || (!!collaborating.value && editor.value?.options.extensions !== extensions.value),
);
const ready = computed(() => (editor.value && !locked.value && !waiting.value ? editor.value : undefined));

// A collaborative editor's content is the document's, which a value from elsewhere doesn't replace for everyone.
watch(
    [editor, collaborating, () => value, () => urls],
    ([current, together, next, sources]) => {
        if (!current || together || sameJson(next, written)) return;
        written = next;
        current.commands.setContent(toContent(next, sources), { emitUpdate: false });
    },
    { flush: 'post' },
);

// Once the document holds the draft, the form takes what it holds, which others may have edited since the save. A
// document that started from the form's value, or that still holds it, leaves the form as it was.
watch(
    [editor, () => !!collaborating.value && !waiting.value],
    ([current, synced]) => {
        if (!current || !synced) return;
        const next = read(current);
        taken = current;
        written = next;
        if (!collaborating.value?.seeded && !holds(current, value)) emit('change', next);
    },
    { flush: 'post' },
);

// Without the update that TipTap emits by default, which would write the editor's reading of the value back as an edit
// and leave a form that the user never touched unsaved.
watch([editor, () => !locked.value && !waiting.value], ([current, editable]) => current?.setEditable(editable, false), {
    flush: 'post',
});

const { attach, uploading, failure } = useAttachments(
    () => ({ target, field: path ?? component.name, maxSize: component.fileAttachmentsMaxSize, trackUpload }),
    (token, file) => editor.value && insertUpload(editor.value, token, file),
);

const triggers = computed(() =>
    editorTriggers({
        url: serverUrl.value,
        mentions: !!component.mentions,
        mergeTags: component.mergeTags ?? [],
    }),
);
const adapter = computed(() => (editor.value && triggers.value.length > 0 ? editorAdapter(editor.value) : undefined));

const floating = computed(() => component.floatingToolbars ?? {});
const tools = provideTools(
    () => ready.value,
    () => ({
        tools: [...new Set([...toolsOf(component.toolbarButtons), ...Object.values(floating.value).flat()])],
        colors: component.textColors ?? [],
        blocks: component.customBlocks ?? [],
        mergeTags: component.mergeTags ?? [],
    }),
    {
        attach: () => picker.open(),
        insertBlock: (block) => (blockEdit.value = { block }),
        openLink: (anchor) => popover.value?.open(anchor),
    },
);

function place(config: Record<string, unknown>) {
    const { block, pos } = blockEdit.value ?? {};
    if (editor.value && block) placeBlock(editor.value, { id: block.id, config }, pos);
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <div ref="box" :data-table-toolbar="floating.table && ''" class="relative">
            <InputGroup
                :aria-disabled="disabled || undefined"
                :class="cn('h-auto flex-col items-stretch', disabled && 'opacity-50')"
            >
                <EditorTools
                    v-if="ready"
                    :groups="component.toolbarButtons"
                    :label="t('forms.fields.editor.toolbar', { label: component.label })"
                    :sticky="!component.withoutStickyToolbar"
                />
                <EditorContent :editor="editor" />
                <template v-if="ready">
                    <FloatingToolbars :editor="ready" :toolbars="floating" :container="box" />
                    <LinkPopover ref="popover" :editor="ready" :active="tools.states.link?.active ?? false" />
                </template>
            </InputGroup>
            <TriggerMenu v-if="adapter && !locked" :editor="adapter" :triggers="triggers" @open-change="onMenu">
                <MentionList
                    :label="t('forms.fields.editor.suggestions')"
                    :empty="t('forms.fields.editor.no_suggestions')"
                />
            </TriggerMenu>
        </div>
        <PartSuspense v-if="editor && blockEdit && resourceUrl">
            <BlockDialog
                :url="serverUrl"
                :resource-url="resourceUrl"
                :edit="blockEdit"
                @saved="place"
                @closed="blockEdit = null"
            />
        </PartSuspense>
        <FileInput
            :controller="picker"
            :value="NO_FILES"
            multiple
            :accept="component.fileAttachmentsAcceptedFileTypes.join(',') || 'image/*'"
            :announcement="() => null"
            class="hidden"
            @value-change="(_, details) => attach(details.added)"
            @reject="
                (rejected) =>
                    (failure =
                        rejected.length > 0
                            ? t('forms.fields.file_upload.wrong_type', { label: rejected[0].file.name })
                            : undefined)
            "
        />
        <AttachmentStatus :uploading="uploading" :failure="failure" />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
