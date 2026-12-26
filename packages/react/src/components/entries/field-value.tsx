import {
    type CodeEntry,
    type ColorEntry,
    type EntryComponent,
    type IconEntry,
    iconLabel,
    type KeyValueEntry,
    type OptionLabel,
    type PresentedField,
    type SelectOption,
    type TextEntry,
} from '@halogenhq/core';
import { editorUrl } from '@halogenhq/core/rich-content';
import { isBlank } from '@halogenhq/core/table';
import { BrowserSuspense } from '@/components/suspense';
import type { TextFormat } from '@/components/columns/text-column';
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
}: {
    component: PresentedField;
    value: unknown;
    optionLabel?: OptionLabel;
    // Of the resource whose form holds the field, which previews an editor's custom blocks.
    resourceUrl?: string;
    recordKey?: string;
}) {
    const { name, label, hiddenLabel, inlineLabel } = component;
    const base = { name, label, hiddenLabel, inlineLabel };
    const text = (props: Partial<TextEntry> & Pick<TextFormat, 'codes'>, shown: unknown = value) => (
        <EntryView component={{ component: 'TextEntry', ...base, ...props } as EntryComponent} value={shown} />
    );
    const source = 'optionsSource' in component ? component.optionsSource : undefined;
    switch (component.component) {
        case 'TextInput':
            return text({}, affixed(component, value));
        case 'Select':
        case 'Radio':
        case 'ToggleButtons':
        case 'CheckboxList':
            return text(
                {
                    list: Array.isArray(value),
                    nameOf: source?.kind,
                    codes: source?.codes,
                },
                chosen(component, value, optionLabel),
            );
        // A tree's records come from the server, which names the chosen one.
        case 'TreeSelect':
            return text({}, chosen({}, value, optionLabel));
        case 'Toggle':
        case 'Checkbox':
            return text({});
        case 'TagsInput':
            return text({ badge: true });
        case 'DateTimePicker':
            return text({ format: component.withoutTime ? 'date' : 'dateTime', timezone: component.timezone });
        case 'TimePicker':
            return text({ format: 'time' });
        case 'ColorPicker':
            return (
                <EntryView
                    component={{ component: 'ColorEntry', ...base } as ColorEntry & EntryComponent}
                    value={value}
                />
            );
        case 'IconPicker':
            return (
                <EntryView
                    component={
                        {
                            component: 'IconEntry',
                            ...base,
                            labels: typeof value === 'string' ? [{ value, label: iconLabel(value) }] : undefined,
                        } as IconEntry & EntryComponent
                    }
                    value={value}
                />
            );
        case 'PhoneInput':
            return text({ phone: component.format ?? 'international' });
        case 'KeyValue':
            return (
                <EntryView
                    component={
                        {
                            component: 'KeyValueEntry',
                            ...base,
                            keyLabel: component.keyLabel,
                            valueLabel: component.valueLabel,
                        } as KeyValueEntry & EntryComponent
                    }
                    value={value}
                />
            );
        case 'CodeEditor':
            return (
                <EntryView
                    component={
                        { component: 'CodeEntry', ...base, language: component.language } as CodeEntry & EntryComponent
                    }
                    value={value}
                />
            );
        case 'MarkdownEditor':
        case 'RichEditor': {
            const source = typeof value === 'string' ? value : '';
            const markdown = component.component === 'MarkdownEditor';
            const blocksUrl =
                resourceUrl && 'customBlocks' in component && component.customBlocks?.length
                    ? editorUrl(resourceUrl, name, recordKey)
                    : undefined;
            return (
                <BrowserSuspense fallback={<Skeleton aria-hidden className="h-16 w-full" />}>
                    <RichText source={source} markdown={markdown} blocksUrl={blocksUrl}>
                        {(html) => text({ html: true }, html || null)}
                    </RichText>
                </BrowserSuspense>
            );
        }
        default:
            return text({});
    }
}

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
    const options = [...(component.options ?? []), ...(component.optionGroups ?? []).flatMap((group) => group.options)];
    const label = (item: unknown) => options.find((option) => option.value === String(item))?.label ?? item;
    return Array.isArray(value) ? value.map(label) : label(value);
}
