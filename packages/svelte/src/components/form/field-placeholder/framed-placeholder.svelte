<script module lang="ts">
    // The padding is the toolbar's rows and the box's edges.
    const EDITOR_HEIGHTS: { [Name in FieldComponent['component']]?: string } = {
        RichEditor: 'min-h-(--editor-min-height) pt-11.75 pointer-coarse:pt-15.75',
        MarkdownEditor: 'min-h-(--editor-min-height) pt-11.75',
        CodeEditor: 'min-h-(--code-editor-min-height) pt-0.5',
    };

    // The avatar's zone is a row beside its portrait, and an empty one of any other layout has its icon above its words.
    function fileFieldHeight({ avatar }: FileUpload, value: FormDataConvertible) {
        const isEmpty = Array.isArray(value) ? value.length === 0 : !value;
        if (avatar) return 'h-18';
        return isEmpty ? 'h-38' : 'h-27';
    }
</script>

<script lang="ts">
    import type { FieldComponent, FileUpload } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import ControlPlaceholder from './control-placeholder.svelte';
    import LabelledPlaceholder from './labelled-placeholder.svelte';
    import TextPlaceholder from './text-placeholder.svelte';

    // A control's within its field's frame. An editor's is as tall as the editor starts, with its toolbar and its text, which
    // a locked rich editor shows alone. A file field's is as its zone, with the row of a file that it holds, and as a
    // control's while it is locked.
    let {
        component,
        value,
        disabled,
        labelInside,
    }: { component: FieldComponent; value: FormDataConvertible; disabled: boolean; labelInside: boolean } = $props();
    const t = useTranslator();
    const isLocked = $derived(disabled || !!component.readOnly);
    const isText = $derived(component.component === 'RichEditor');
    const isTextAlone = $derived(isText && isLocked);
    const editorHeight = $derived(EDITOR_HEIGHTS[component.component]);
    const minHeight = $derived(
        'minHeight' in component && !isTextAlone ? (component.minHeight ?? undefined) : undefined,
    );
</script>

{#if labelInside}
    <LabelledPlaceholder label={component.label} />
{:else if editorHeight}
    <Skeleton
        role="status"
        class={cn('box-content rounded-lg', isTextAlone ? 'p-px' : editorHeight)}
        style={minHeight && styleOf({ 'min-height': minHeight })}
    >
        <span class="sr-only">{t('forms.fields.editor.loading', { label: component.label })}</span>
        {#if isText}<TextPlaceholder {value} />{/if}
    </Skeleton>
{:else if component.component === 'FileUpload' && !isLocked}
    <Skeleton aria-hidden="true" class={cn('rounded-lg', fileFieldHeight(component, value))} />
{:else}
    <ControlPlaceholder />
{/if}
