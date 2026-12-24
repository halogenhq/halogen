<script lang="ts">
    import { storedBlockPreview } from '@halogenhq/core/rich-content';
    import type { CustomBlockOptions } from '@halogenhq/core/rich-editor';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    let {
        attrs,
        options,
        editable,
        pos,
        onDelete,
    }: {
        attrs: Record<string, unknown>;
        options: CustomBlockOptions;
        editable: boolean;
        // Where the block is in the document.
        pos: () => number | undefined;
        onDelete: () => void;
    } = $props();
    const t = useTranslator();
    const id = $derived(attrs.id as string);
    const config = $derived(attrs.config as Record<string, unknown>);
    const stored = $derived(JSON.stringify(config));
    const block = $derived(options.blocks.find((candidate) => candidate.id === id) ?? { id, label: id });
    const preview = $derived(storedBlockPreview(options.url, id, JSON.parse(stored) as Record<string, unknown>));
</script>

<div data-drag-handle="" class="my-2 rounded-lg border border-input bg-background">
    <div class="flex items-center gap-2 border-b border-input px-2 py-1 text-sm font-medium">
        {#if 'icon' in block && block.icon}
            <Icon name={block.icon} aria-hidden="true" class="size-4 text-muted-foreground" />
        {/if}
        <span class="min-w-0 flex-1 truncate">{block.label}</span>
        {#if editable}
            <NameTip name={t('forms.fields.editor.edit_block', { label: block.label })}>
                {#snippet render({ props })}
                    <Button
                        {...props}
                        type="button"
                        variant="ghost"
                        size="icon-sm"
                        onclick={() => options.edit({ block, config, pos: pos() })}
                    >
                        <PencilIcon aria-hidden="true" />
                    </Button>
                {/snippet}
            </NameTip>
            <NameTip name={t('forms.fields.editor.delete_block', { label: block.label })}>
                {#snippet render({ props })}
                    <Button {...props} type="button" variant="ghost" size="icon-sm" onclick={onDelete}>
                        <Trash2Icon aria-hidden="true" />
                    </Button>
                {/snippet}
            </NameTip>
        {/if}
    </div>
    <div class="p-3">
        {#await preview}
            <Skeleton class="h-16 w-full" />
        {:then html}
            <!-- eslint-disable-next-line svelte/no-at-html-tags -- the application's own, which the server answers -->
            <div>{@html html}</div>
        {:catch}
            <p role="alert" class="text-sm text-destructive">{t('forms.fields.editor.block_failed')}</p>
        {/await}
    </div>
</div>
