<script module lang="ts">
    import { type OptionLabel, type PresentedField } from '@halogenhq/core';
    import { entryOf } from '@halogenhq/core/value-look';
    import { lazyPart } from '@/lib/lazy';

    // Loaded on the first View page that shows Markdown or rich text, since it brings marked and DOMPurify.
    const RichText = lazyPart(() => import('@/components/entries/rich-text/rich-text.svelte'), 'RichText');
</script>

<script lang="ts">
    import { editorUrl } from '@halogenhq/core/rich-content';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import { EntryView } from '@/components/entries/entry';
    import { Skeleton } from '@/components/ui/skeleton';

    // A View page without an infolist shows its form's fields this way, with no control, hint, placeholder or toolbar.
    // `optionLabel` names what a relationship field chose.
    let {
        component,
        value,
        optionLabel,
        resourceUrl,
        recordKey,
        idPrefix,
    }: {
        component: PresentedField;
        value: unknown;
        optionLabel?: OptionLabel;
        // Of the resource whose form holds the field, which previews an editor's custom blocks.
        resourceUrl?: string;
        recordKey?: string;
        idPrefix?: string;
    } = $props();

    const shown = $derived(entryOf(component, value, optionLabel));
    const editor = $derived.by(() => {
        if (component.component !== 'MarkdownEditor' && component.component !== 'RichEditor') return null;
        return {
            source: typeof value === 'string' ? value : '',
            markdown: component.component === 'MarkdownEditor',
            blocksUrl:
                resourceUrl && 'customBlocks' in component && component.customBlocks?.length
                    ? editorUrl(resourceUrl, component.name, recordKey)
                    : undefined,
        };
    });
</script>

{#if editor}
    <BrowserSuspense>
        <RichText {...editor}>
            {#snippet children(html: string)}<EntryView
                    component={shown.component}
                    value={html || null}
                    {idPrefix}
                />{/snippet}
        </RichText>
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-16 w-full" />{/snippet}
    </BrowserSuspense>
{:else}
    <EntryView {...shown} {idPrefix} />
{/if}
