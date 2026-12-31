import type { EntryComponent, PresentedField } from './components';
import type { OptionLabel, SelectOption, TextEntry } from './contract.gen';
import { inputFormat } from './field-text';
import { iconLabel } from './icon-nodes';
import type { TextFormat } from './value-look';

type Shown = { component: EntryComponent; value: unknown };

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

// The entry that shows what a form's field holds, on a View page without an infolist.
export function entryOf(component: PresentedField, value: unknown, optionLabel?: OptionLabel): Shown {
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
            return text(inputFormat(component));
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
            // A day is the one that the moment behind it has in UTC, as its picker shows it.
            return component.withoutTime
                ? text({ format: 'date', timezone: 'UTC' })
                : text({ format: 'dateTime', timezone: component.timezone });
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
