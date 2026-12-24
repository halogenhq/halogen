<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import XIcon from '@lucide/svelte/icons/x';
    import { SortableHandle, SortableItem } from '@/components/fields/sortable';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import FileBox from './file-box.svelte';
    import FileItem from './file-item.svelte';
    import type { FileItemValue } from './files';

    let {
        item,
        component,
        layout,
        open,
        instructions,
        removable,
        isFirst,
        isLast,
        onMove,
        onRemove,
    }: {
        item: FileItemValue;
        component: FileUpload;
        layout: string;
        open?: ReturnType<FileOpeners['opener']>;
        // The id of the sortable list's instructions, whose item the file then is.
        instructions?: string;
        removable: boolean;
        isFirst: boolean;
        isLast: boolean;
        onMove: (by: number) => void;
        onRemove: () => void;
    } = $props();
    const t = useTranslator();
    const label = $derived({ label: item.label });
</script>

{#snippet handle()}<SortableHandle value={item.value} label={item.label} instructions={instructions!} />{/snippet}

{#snippet file()}
    <FileItem {item} {layout} {component} {open} handle={instructions ? handle : undefined}>
        {#if instructions && component.reorderableWithButtons}
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={isFirst}
                aria-label={t('forms.fields.file_upload.move_up', label)}
                onclick={() => onMove(-1)}
            >
                <ArrowUpIcon aria-hidden="true" />
            </Button>
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                disabled={isLast}
                aria-label={t('forms.fields.file_upload.move_down', label)}
                onclick={() => onMove(1)}
            >
                <ArrowDownIcon aria-hidden="true" />
            </Button>
        {/if}
        {#if removable}
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                aria-label={t('forms.fields.file_upload.remove', label)}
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
