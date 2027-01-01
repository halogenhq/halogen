import type { OptionLabel, PresentedField } from '@halogenhq/core';
import { editorUrl } from '@halogenhq/core/rich-content';
import { entryOf } from '@halogenhq/core/value-look';
import { BrowserSuspense } from '@/components/suspense';
import { EntryView } from '@/components/entries/entry';
import { Skeleton } from '@/components/ui/skeleton';
import { lazyExport } from '@/lib/lazy';

// Loaded on the first View page that shows Markdown or rich text, since it brings marked and DOMPurify.
const RichText = lazyExport(() => import('@/components/entries/rich-text'), 'RichText');

// A View page without an infolist shows its form's fields this way, with no control, hint, placeholder or toolbar.
// `optionLabel` names what a relationship field chose.
export function FieldValue({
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
}) {
    const shown = entryOf(component, value, optionLabel);
    if (component.component !== 'MarkdownEditor' && component.component !== 'RichEditor')
        return <EntryView {...shown} idPrefix={idPrefix} />;
    const blocksUrl =
        resourceUrl && 'customBlocks' in component && component.customBlocks?.length
            ? editorUrl(resourceUrl, component.name, recordKey)
            : undefined;
    return (
        <BrowserSuspense fallback={<Skeleton aria-hidden className="h-16 w-full" />}>
            <RichText
                source={typeof value === 'string' ? value : ''}
                markdown={component.component === 'MarkdownEditor'}
                blocksUrl={blocksUrl}
            >
                {(html) => <EntryView component={shown.component} value={html || null} idPrefix={idPrefix} />}
            </RichText>
        </BrowserSuspense>
    );
}
