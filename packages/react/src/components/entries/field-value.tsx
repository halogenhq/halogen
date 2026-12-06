import type {
    CodeEntry,
    ColorEntry,
    EntryComponent,
    FieldComponent,
    KeyValueEntry,
    OptionLabel,
    SelectOption,
    TextEntry,
} from '@halogenhq/core';
import { cn } from 'cn';
import { lazy, Suspense } from 'react';
import { EntryView } from '@/components/entries/entry';
import { Skeleton } from '@/components/ui/skeleton';

// Loaded on the first View page that shows Markdown or rich text, since it brings marked and DOMPurify.
const RichText = lazy(() => import('@/components/entries/rich-text').then((module) => ({ default: module.RichText })));

/** The fields that a View page can show as read-only values; the others show their disabled control. */
export type PresentedField = Exclude<
    FieldComponent,
    { component: 'Hidden' | 'FileUpload' | 'Repeater' | 'Builder' | 'Slider' }
>;

/**
 * Whether the View page shows the field as its read-only value, as `FieldValue` does. A field with affix actions, such
 * as a copy button, keeps its read-only control, which holds them.
 */
export function isPresented(component: FieldComponent): component is PresentedField {
    if ('suffixActions' in component && component.suffixActions?.length) return false;
    if ('prefixActions' in component && component.prefixActions?.length) return false;
    switch (component.component) {
        case 'Hidden':
        case 'FileUpload':
        case 'Repeater':
        case 'Builder':
        case 'Slider':
            return false;
        // A rich editor's JSON document has no HTML to show, so it keeps its editor.
        case 'RichEditor':
            return !component.json;
        default:
            return true;
    }
}

/**
 * A field of a View page without an infolist, as an entry shows it: its value as text, the label of the option it
 * chose, a yes or no, a date in the viewer's locale and time zone, a swatch, code, pairs, or rendered Markdown and rich
 * text, under its label, or a dash without one. It has no control, hint, placeholder or toolbar. `optionLabel` names
 * what a relationship field chose.
 */
export function FieldValue({
    component,
    value,
    optionLabel,
}: {
    component: PresentedField;
    value: unknown;
    optionLabel?: OptionLabel;
}) {
    const { name, label, hiddenLabel, inlineLabel } = component;
    const base = { name, label, hiddenLabel, inlineLabel };
    const text = (props: Partial<TextEntry>, shown: unknown = value) => (
        <EntryView component={{ component: 'TextEntry', ...base, ...props } as EntryComponent} value={shown} />
    );
    switch (component.component) {
        case 'TextInput':
        case 'Textarea':
            return <ReadOnlyText component={component} value={value} />;
        case 'Select':
        case 'Radio':
        case 'ToggleButtons':
        case 'CheckboxList':
            return text({ list: Array.isArray(value) }, chosen(component, value, optionLabel));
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
            return text({});
        case 'ColorPicker':
            return (
                <EntryView
                    component={{ component: 'ColorEntry', ...base } as ColorEntry & EntryComponent}
                    value={value}
                />
            );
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
            return (
                <Suspense fallback={<Skeleton aria-hidden className="h-16 w-full" />}>
                    <RichText source={source} markdown={markdown}>
                        {(html) => text({ html: true }, html || null)}
                    </RichText>
                </Suspense>
            );
        }
        default:
            return text({});
    }
}

/**
 * A text field's value as text under its label, read-only: it keeps the text box's role, which names it by its label
 * and says that it is read-only, so that a screen reader reads it as the field it shows, and takes the focus as a
 * read-only input does.
 */
function ReadOnlyText({
    component,
    value,
}: {
    component: Extract<PresentedField, { component: 'TextInput' | 'Textarea' }>;
    value: unknown;
}) {
    const labelId = `${component.name}-label`;
    const blank = value === null || value === undefined || value === '';
    const prefix = component.component === 'TextInput' ? component.prefix : undefined;
    const suffix = component.component === 'TextInput' ? component.suffix : undefined;
    return (
        <div className={cn('flex min-w-0 gap-1', component.inlineLabel ? 'flex-row items-start gap-4' : 'flex-col')}>
            <span
                id={labelId}
                className={cn(
                    'text-xs font-medium text-muted-foreground',
                    component.hiddenLabel && 'sr-only',
                    component.inlineLabel && 'w-32 shrink-0 pt-0.5 sm:w-40',
                )}
            >
                {component.label}
            </span>
            <div
                role="textbox"
                tabIndex={0}
                aria-readonly
                aria-labelledby={labelId}
                aria-multiline={component.component === 'Textarea' || undefined}
                className={cn(
                    'min-w-0 rounded-sm text-sm break-words whitespace-pre-line',
                    blank ? 'text-muted-foreground' : 'text-foreground',
                )}
            >
                {blank ? '—' : [prefix, String(value), suffix].filter(Boolean).join('')}
            </div>
        </div>
    );
}

/** The labels of the options that `value` chose, or of the related records that `optionLabel` names. */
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
