<script module lang="ts">
    import {
        iconLabel,
        type EntryComponent,
        type OptionLabel,
        type PresentedField,
        type SelectOption,
        type TextEntry,
    } from '@halogenhq/core';
    import { isBlank } from '@halogenhq/core/table';
    import type { TextFormat } from '@/components/columns/text-column';
    import { lazyPart } from '@/lib/lazy';

    type Shown = { component: EntryComponent; value: unknown };

    // A unit in words stands apart from its number, as in "14 min", and a symbol doesn't, as in "14%".
    function affixed(component: Extract<PresentedField, { component: 'TextInput' }>, value: unknown): unknown {
        if (isBlank(value)) return value;
        const { prefix = '', suffix = '' } = component;
        return `${prefix}${String(value)}${/^\p{L}/u.test(suffix) ? '\u00a0' : ''}${suffix}`;
    }

    function chosen(
        component: { options?: SelectOption[]; optionGroups?: { options: SelectOption[] }[] },
        value: unknown,
        optionLabel?: OptionLabel,
    ): unknown {
        if (typeof optionLabel === 'string') return optionLabel;
        if (Array.isArray(optionLabel)) return optionLabel.map((option) => option.label);
        const options = [
            ...(component.options ?? []),
            ...(component.optionGroups ?? []).flatMap((group) => group.options),
        ];
        const label = (item: unknown) => options.find((option) => option.value === String(item))?.label ?? item;
        return Array.isArray(value) ? value.map(label) : label(value);
    }

    // The entry that shows what the field holds.
    function entryOf(component: PresentedField, value: unknown, optionLabel?: OptionLabel): Shown {
        const { name, label, hiddenLabel, inlineLabel } = component;
        const base = { name, label, hiddenLabel, inlineLabel };
        const entry = (props: { component: EntryComponent['component']; [option: string]: unknown }): Shown => ({
            component: { ...base, ...props } as EntryComponent,
            value,
        });
        const text = (props: Partial<TextEntry> & Pick<TextFormat, 'codes'>, shown = value): Shown => ({
            component: { component: 'TextEntry', ...base, ...props } as EntryComponent,
            value: shown,
        });
        const source = 'optionsSource' in component ? component.optionsSource : undefined;
        switch (component.component) {
            case 'TextInput':
                return text({}, affixed(component, value));
            case 'Select':
            case 'Radio':
            case 'ToggleButtons':
            case 'CheckboxList':
                return text(
                    { list: Array.isArray(value), nameOf: source?.kind, codes: source?.codes },
                    chosen(component, value, optionLabel),
                );
            // A tree's records come from the server, which names the chosen one.
            case 'TreeSelect':
                return text({}, chosen({}, value, optionLabel));
            case 'TagsInput':
                return text({ badge: true });
            case 'DateTimePicker':
                return text({ format: component.withoutTime ? 'date' : 'dateTime', timezone: component.timezone });
            case 'TimePicker':
                return text({ format: 'time' });
            case 'ColorPicker':
                return entry({ component: 'ColorEntry' });
            case 'IconPicker': {
                const labels = typeof value === 'string' ? [{ value, label: iconLabel(value) }] : undefined;
                return entry({ component: 'IconEntry', labels });
            }
            case 'PhoneInput':
                return text({ phone: component.format ?? 'international' });
            case 'KeyValue': {
                const { keyLabel, valueLabel } = component;
                return entry({ component: 'KeyValueEntry', keyLabel, valueLabel });
            }
            case 'CodeEditor':
                return entry({ component: 'CodeEntry', language: component.language });
            case 'MarkdownEditor':
            case 'RichEditor':
                return text({ html: true });
            default:
                return text({});
        }
    }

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
    }: {
        component: PresentedField;
        value: unknown;
        optionLabel?: OptionLabel;
        // Of the resource whose form holds the field, which previews an editor's custom blocks.
        resourceUrl?: string;
        recordKey?: string;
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
            {#snippet children(html: string)}<EntryView component={shown.component} value={html || null} />{/snippet}
        </RichText>
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-16 w-full" />{/snippet}
    </BrowserSuspense>
{:else}
    <EntryView {...shown} />
{/if}
