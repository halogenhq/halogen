<script module lang="ts">
    // The attached images' files, by token. They outlive the editor, as a tab that hides it unmounts it.
    const previews = new Map<string, string>();
</script>

<script lang="ts">
    import {
        errorId,
        type FieldProps,
        type MarkdownEditor,
        type MarkdownEditorTool,
        type UploadTarget,
    } from '@halogenhq/core';
    import { markdownEdit, type Edit } from '@halogenhq/core/markdown-edit';
    import { markdownImage } from '@halogenhq/core/rich-content';
    import { matchesShortcut } from '@ui-sdk/core';
    import type { ChangeEventHandler } from 'svelte/elements';
    import AttachmentStatus from '@/components/fields/attachment-status.svelte';
    import EditorToolbar from '@/components/fields/editor-toolbar.svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import ToolButton from '@/components/fields/tool-button.svelte';
    import { useAttachments } from '@/components/fields/use-attachments.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
    import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { useTranslator } from '@/lib/i18n';
    import MarkdownPreview from './markdown-preview.svelte';
    import { TOOLS } from './tools';

    // The server stores the Markdown as written, so the preview sanitizes its HTML. An attached image goes in as
    // `![name](token)`, which the save turns into the image's URL.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        target,
        path,
        trackUpload,
    }: FieldProps<MarkdownEditor> & {
        target?: UploadTarget;
        // The field's name, or in a repeater's items, as `notes.body`.
        path?: string;
        trackUpload?: () => () => void;
    } = $props();
    const t = useTranslator();
    const text = $derived(value == null ? '' : String(value));
    const locked = $derived(disabled || !!component.readOnly);
    let tab = $state('write');
    let textarea: HTMLTextAreaElement | null = null;
    let picker = $state<HTMLInputElement>();
    const write = (next: string) => onChange(component.nullable && next === '' ? null : next);
    const attachments = useAttachments(
        () => ({ target, field: path ?? component.name, maxSize: component.fileAttachmentsMaxSize, trackUpload }),
        insertImage,
    );
    const size = $derived(
        [
            component.minHeight && `min-height: ${component.minHeight}`,
            component.maxHeight && `max-height: ${component.maxHeight}`,
        ]
            .filter(Boolean)
            .join('; ') || undefined,
    );

    function holdTextarea(element: HTMLTextAreaElement) {
        textarea = element;
        return () => (textarea = null);
    }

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
        if (!textarea) return;
        if (tool === 'attachFiles') return picker?.click();
        textarea.focus();
        if (tool === 'undo' || tool === 'redo') return void document.execCommand?.(tool);
        edit(textarea, markdownEdit(textarea.value, textarea.selectionStart, textarea.selectionEnd, tool));
    }

    function insertImage(token: string, file: File) {
        previews.set(token, URL.createObjectURL(file));
        if (!textarea) return;
        textarea.focus();
        const at = textarea.selectionEnd;
        const insert = `${at > 0 && textarea.value[at - 1] !== '\n' ? '\n' : ''}${markdownImage(file.name, token)}\n`;
        edit(textarea, { from: at, to: at, insert, select: [at + insert.length, at + insert.length] });
    }

    function onkeydown(event: KeyboardEvent) {
        const pressed = component.toolbarButtons.flat().find((tool) => {
            const { keys } = TOOLS[tool];
            // The textarea undoes and redoes by itself.
            return keys && tool !== 'undo' && tool !== 'redo' && matchesShortcut(event, keys);
        });
        if (!pressed) return;
        event.preventDefault();
        run(pressed);
    }

    const pick: ChangeEventHandler<HTMLInputElement> = ({ currentTarget: input }) => {
        void attachments.attach([...(input.files ?? [])]);
        input.value = '';
    };
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <InputGroup class="h-auto">
        <Tabs bind:value={() => tab, (next) => next != null && (tab = next)} class="w-full gap-0">
            <InputGroupAddon align="block-start" class="border-b">
                <TabsList variant="line">
                    <TabsTrigger value="write">{t('forms.fields.editor.write')}</TabsTrigger>
                    <TabsTrigger value="preview">{t('forms.fields.editor.preview')}</TabsTrigger>
                </TabsList>
            </InputGroupAddon>
            <TabsContent value="write" keepMounted>
                {#if !locked}
                    <InputGroupAddon align="block-start" class="border-b">
                        <EditorToolbar
                            groups={component.toolbarButtons}
                            label={t('forms.fields.editor.toolbar', { label: component.label })}
                        >
                            {#snippet tool(tool)}
                                {@const { icon: Icon, label, keys } = TOOLS[tool]}
                                {#if tool !== 'attachFiles' || target}
                                    <ToolButton label={t(label)} {keys} onRun={() => run(tool)}>
                                        <Icon aria-hidden="true" />
                                    </ToolButton>
                                {/if}
                            {/snippet}
                        </EditorToolbar>
                    </InputGroupAddon>
                {/if}
                <InputGroupTextarea
                    {@attach holdTextarea}
                    {id}
                    name={component.name}
                    required={component.required}
                    {disabled}
                    readonly={component.readOnly ?? undefined}
                    placeholder={component.placeholder ?? undefined}
                    maxlength={component.maxLength ?? undefined}
                    minlength={component.minLength ?? undefined}
                    bind:value={() => text, (next) => write(String(next ?? ''))}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                    spellcheck="true"
                    class="block min-h-40 w-full resize-y font-mono"
                    style={size}
                    {onkeydown}
                    onblur={onBlur}
                />
            </TabsContent>
            <TabsContent value="preview" class="min-h-40 overflow-y-auto px-2.5 py-2" style={size}>
                {#if tab === 'preview'}<MarkdownPreview markdown={text} {previews} />{/if}
            </TabsContent>
        </Tabs>
    </InputGroup>
    {#if target}
        <input
            bind:this={picker}
            type="file"
            hidden
            tabindex="-1"
            multiple
            accept={component.fileAttachmentsAcceptedFileTypes?.join(',') || 'image/*'}
            onchange={pick}
        />
    {/if}
    <AttachmentStatus uploading={attachments.uploading} failure={attachments.failure} />
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
