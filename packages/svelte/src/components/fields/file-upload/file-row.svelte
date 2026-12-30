<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import type { FileItemValue } from '@halogenhq/core/files';
    import XIcon from '@lucide/svelte/icons/x';
    import { SortableButtons, SortableHandle, SortableItem } from '@/components/fields/sortable';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import FileBox from './file-box.svelte';
    import FileItem from './file-item.svelte';

    let {
        item,
        component,
        layout,
        open,
        instructions,
        removable,
        onRemove,
    }: {
        item: FileItemValue;
        component: FileUpload;
        layout: string;
        open?: ReturnType<FileOpeners['opener']>;
        // The id of the sortable list's instructions, whose item the file then is.
        instructions?: string;
        removable: boolean;
        onRemove: () => void;
    } = $props();
    const t = useTranslator();
</script>

{#snippet handle()}<SortableHandle value={item.value} label={item.label} instructions={instructions!} />{/snippet}

{#snippet moves()}<SortableButtons value={item.value} label={item.label} inline={layout === 'grid'} />{/snippet}

{#snippet file()}
    <FileItem
        {item}
        {layout}
        {component}
        {open}
        handle={instructions ? handle : undefined}
        moves={instructions && !component.withoutReorderingButtons ? moves : undefined}
    >
        {#if removable}
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                data-file-remove=""
                aria-label={t('forms.fields.file_upload.remove', { label: item.label })}
                onclick={onRemove}
            >
                <XIcon aria-hidden="true" />
            </Button>
        {/if}
    </FileItem>
{/snippet}

{#if instructions}
    <SortableItem value={item.value}>
        {#snippet render({ props })}<FileBox {...props} {layout}>{@render file()}</FileBox>{/snippet}
    </SortableItem>
{:else}
    <FileBox {layout}>{@render file()}</FileBox>
{/if}
