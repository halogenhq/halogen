<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The modal loads the form renderer, so it loads as it first opens.
    const BlockDialog = lazyPart(() => import('./block-dialog.svelte'), 'BlockDialog');

    // File Input holds no file of its own: each goes to the upload as it is chosen.
    const NO_FILES: File[] = [];
</script>

<script lang="ts">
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
    import type { AnyExtension, Editor } from '@tiptap/core';
    import { createFileInputController, FileInput } from '@ui-sdk/svelte/file-input';
    import { TriggerMenu } from '@ui-sdk/svelte/trigger-menu';
    import { getAllContexts, untrack } from 'svelte';
    import AttachmentStatus from '@/components/fields/attachment-status.svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { useAttachments } from '@/components/fields/use-attachments.svelte';
    import MentionList from '@/components/patterns/mention-list.svelte';
    import { useLiveFields } from '@/components/presence-avatars';
    import Suspense from '@/components/suspense.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputGroup } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { customBlockView } from './custom-block.svelte';
    import EditorTools from './editor-tools.svelte';
    import FloatingToolbars from './floating-toolbars.svelte';
    import LinkPopover from './link-popover.svelte';
    import type { RichEditorProps } from './props';
    import { provideTools } from './tools.svelte';
    import { useCollaboration } from './use-collaboration.svelte';
    import { useTiptap } from './use-tiptap.svelte';

    // The server sanitizes whatever it receives. An attached image goes in with its token in `data-id`. A `collaborative`
    // editor of a record's live form edits one document with the others there, which saving publishes; a save settles the
    // images attached in it, whose paths and URLs then reach every open editor. A read-only or disabled editor joins no
    // document, as the server lets no one join one that they can't write.
    let {
        component,
        value,
        id,
        ariaDescribedBy,
        error,
        disabled,
        onChange,
        onBlur,
        target,
        path,
        urls,
        trackUpload,
        resourceUrl,
        registered,
    }: RichEditorProps & { registered: AnyExtension[] } = $props();
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const live = useLiveFields();
    const blockView = customBlockView(getAllContexts());
    const locked = $derived(disabled || !!component.readOnly);
    const serverUrl = $derived(resourceUrl ? editorUrl(resourceUrl, component.name) : '');
    let blockEdit = $state.raw<BlockEdit | null>(null);
    const picker = createFileInputController();
    let box = $state<HTMLElement>();
    let popover = $state<LinkPopover>();
    // The value the editor wrote last, which a value from elsewhere, such as a reset, differs from.
    let written = untrack(() => value);
    // The editor whose shared document the form has read.
    let taken: Editor | undefined;
    let isMenuOpen = false;

    // The document that the server refused to let the user join, whose field they then edit alone.
    let refused = $state<string>();
    // Only a field of the form itself, not one inside a list's item, has a document of its own. It starts from the saved
    // value without the URLs that show its images, which expire while the draft lives on.
    const shared = $derived.by((): CollaborationTarget | null => {
        const { name } = component;
        const { broadcasting } = panel.current;
        if (!component.collaborative || locked || !live || !broadcasting || (path ?? name) !== name) return null;
        if (documentKey({ record: live.record, name }) === refused) return null;
        return { record: live.record, name, broadcasting, content: () => toContent(value) };
    });

    const settings = $derived(
        JSON.stringify({
            placeholder: component.placeholder ?? '',
            linkProtocols: component.linkProtocols ?? [],
            colors: component.textColors ?? [],
            resizableImages: !!component.resizableImages,
            expand: t('forms.fields.editor.details_expand'),
            collapse: t('forms.fields.editor.details_collapse'),
            url: serverUrl,
            blocks: component.customBlocks ?? [],
            mentions: !!component.mentions,
            mergeTags: component.mergeTags ?? [],
            collaborative: !!shared,
        }),
    );
    // Kept while the settings hold, since a collaborative editor starts again with other extensions.
    const ownExtensions = $derived(
        editorExtensions(JSON.parse(settings), {
            registered,
            block: blockView,
            isMenuOpen: () => isMenuOpen,
            edit: (edit) => (blockEdit = edit),
            // The record's images, and this page's previews of uploads, by path or token.
            source: (id) => imageSource(id, urls),
        }),
    );
    const collaborating = useCollaboration(
        () => shared,
        () => ownExtensions,
        () => auth.current.user,
    );
    $effect(() => {
        if (collaborating.current?.refused && shared) refused = documentKey(shared);
    });
    const bound = $derived(collaborating.current?.extensions);
    const extensions = $derived(bound ? [...ownExtensions, ...bound] : ownExtensions);
    // A collaborative editor waits for its document, which holds the content, or until a refusal makes it a plain one.
    const loading = $derived(
        !!collaborating.current && (!collaborating.current.ready || collaborating.current.refused),
    );

    const attributes = $derived({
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
                !locked && `min-height: ${component.minHeight ?? '10rem'};`,
                component.maxHeight && `max-height: ${component.maxHeight}; overflow-y: auto;`,
            ]
                .filter(Boolean)
                .join(' '),
        },
    });
    const read = (from: Editor) => toValue(from, !!component.json, !!component.nullable);
    const tiptap = useTiptap(
        () => ({
            extensions,
            // TipTap's own stylesheet, which the panel's `style-src-elem` takes only with its nonce.
            injectNonce: cspNonce,
            content: collaborating.current ? undefined : toContent(value, urls),
            editable: !locked && !loading,
            onUpdate: ({ editor: updated }) => {
                // Binding the document is an update of its own, which `takeDocument` compares with the form's value.
                if (loading || (collaborating.current && taken !== updated)) return;
                const next = read(updated);
                if (collaborating.current && sameJson(next, written)) return;
                written = next;
                onChange(next);
            },
            onBlur: () => onBlur?.(),
        }),
        () => attributes,
        // A collaborative editor starts again once its extensions load, whose document keeps the content. One that the
        // server refused starts again without them, from the value.
        () => (collaborating.current ? extensions : refused),
    );
    const editor = $derived(tiptap.current);
    // Until the editor in hand is the one that started with the extensions that bind it, it has no toolbar.
    const waiting = $derived(loading || (!!collaborating.current && editor?.options.extensions !== extensions));
    const ready = $derived(editor && !locked && !waiting ? editor : undefined);

    // A collaborative editor's content is the document's, which a value from elsewhere doesn't replace for everyone.
    $effect(() => {
        const next = value;
        const sources = urls;
        if (!editor || collaborating.current || sameJson(next, written)) return;
        written = next;
        editor.commands.setContent(toContent(next, sources), { emitUpdate: false });
    });

    // Once the document holds the draft, the form takes what it holds, which others may have edited since the save. A
    // document that started from the form's value, or that still holds it, leaves the form as it was.
    const synced = $derived(!!collaborating.current && !waiting);
    $effect(() => {
        const current = editor;
        if (!current || !synced) return;
        untrack(() => takeDocument(current));
    });
    function takeDocument(current: Editor) {
        const next = read(current);
        taken = current;
        written = next;
        if (!collaborating.current?.seeded && !holds(current, value)) onChange(next);
    }

    // Without the update that TipTap emits by default, which would write the editor's reading of the value back as an
    // edit and leave a form that the user never touched unsaved.
    $effect(() => editor?.setEditable(!locked && !waiting, false));

    const attachments = useAttachments(
        () => ({ target, field: path ?? component.name, maxSize: component.fileAttachmentsMaxSize, trackUpload }),
        (token, file) => editor && insertUpload(editor, token, file),
    );
    // The first file that the picker refused.
    let wrongType = $state<string>();

    const triggers = $derived(
        editorTriggers({ url: serverUrl, mentions: !!component.mentions, mergeTags: component.mergeTags ?? [] }),
    );
    const adapter = $derived(editor && triggers.length > 0 ? editorAdapter(editor) : undefined);

    const floating = $derived(component.floatingToolbars ?? {});
    const tools = provideTools(
        () => ready,
        () => ({
            tools: [...new Set([...toolsOf(component.toolbarButtons), ...Object.values(floating).flat()])],
            colors: component.textColors ?? [],
            blocks: component.customBlocks ?? [],
            mergeTags: component.mergeTags ?? [],
        }),
        {
            attach: () => picker.open(),
            insertBlock: (block) => (blockEdit = { block }),
            openLink: (anchor) => popover?.open(anchor),
        },
    );

    function place(config: Record<string, unknown>) {
        if (editor && blockEdit) placeBlock(editor, { id: blockEdit.block.id, config }, blockEdit.pos);
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <div bind:this={box} data-table-toolbar={floating.table && ''} class="relative">
        <InputGroup
            aria-disabled={disabled || undefined}
            class={cn('h-auto flex-col items-stretch', disabled && 'opacity-50')}
        >
            {#if ready}
                <EditorTools
                    groups={component.toolbarButtons}
                    label={t('forms.fields.editor.toolbar', { label: component.label })}
                    sticky={!component.withoutStickyToolbar}
                />
            {/if}
            <div {@attach tiptap.hold}></div>
            {#if ready}
                <FloatingToolbars editor={ready} toolbars={floating} container={box} />
                <LinkPopover bind:this={popover} editor={ready} active={tools.states.link?.active ?? false} />
            {/if}
        </InputGroup>
        {#if adapter && !locked}
            <TriggerMenu editor={adapter} {triggers} onOpenChange={(open) => (isMenuOpen = open)}>
                <MentionList
                    label={t('forms.fields.editor.suggestions')}
                    empty={t('forms.fields.editor.no_suggestions')}
                />
            </TriggerMenu>
        {/if}
    </div>
    {#if editor && blockEdit && resourceUrl}
        <Suspense>
            <BlockDialog
                url={serverUrl}
                {resourceUrl}
                edit={blockEdit}
                onSaved={place}
                onClosed={() => (blockEdit = null)}
            />
        </Suspense>
    {/if}
    <FileInput
        controller={picker}
        bind:value={() => NO_FILES, () => {}}
        multiple
        accept={component.fileAttachmentsAcceptedFileTypes.join(',') || 'image/*'}
        announcement={() => null}
        class="hidden"
        onValueChange={(_, details) => {
            wrongType = undefined;
            void attachments.attach(details.added);
        }}
        onReject={(rejected) => (wrongType = rejected[0]?.file.name)}
    />
    <AttachmentStatus
        uploading={attachments.uploading}
        failure={wrongType === undefined
            ? attachments.failure
            : t('forms.fields.file_upload.wrong_type', { label: wrongType })}
    />
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
