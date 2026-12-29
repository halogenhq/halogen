import { type FormField, isCustomField, shownFields } from './components';
import type { ActivityChange, Component, OptionLabel, SelectOption } from './contract.gen';
import { amountText } from './field-text';
import type { Translator } from './i18n';
import { isObject } from './json';
import { itemHeading } from './list-fields';
import { isBlankText } from './whitespace';

// What a write did to one item of a list, with the changes of its fields. An added or a removed item has a value on
// one side alone.
export type ItemChange = { kind: 'changed' | 'added' | 'removed'; name: string; changes: ActivityChange[] };

export type ChangeParts =
    | { kind: 'choices'; added: string[]; removed: string[] }
    | { kind: 'items'; items: ItemChange[]; reordered: boolean };

type ListField = Extract<FormField, { component: 'Repeater' | 'Builder' }>;
type Item = Record<string, unknown>;
// An item on each side that has it, with its place there.
type Pair = { old?: Item; new?: Item; oldAt: number; newAt: number };
// The keys and the titles that a change carries for the lists and the selects inside it.
type Carried = Pick<ActivityChange, 'itemKeys' | 'optionLabels'>;
type Options = { options?: SelectOption[]; optionGroups?: { options: SelectOption[] }[] };

// The items or the choices that a write added, removed and changed. Undefined for a change that reads as its old value
// and its new one.
export function changeParts(change: ActivityChange, t: Translator, locale: string): ChangeParts | undefined {
    const field = change.component as FormField | undefined;
    const [old, current] = [change.old ?? [], change.new ?? []];
    if (!Array.isArray(old) || !Array.isArray(current) || (!change.old && !change.new)) return;
    // What a relation manager linked, or an action reported, has no field.
    if (!field) {
        const isPlain = [...old, ...current].every((item) => typeof item !== 'object');
        return isPlain ? choiceChanges({}, change, old, current) : undefined;
    }
    if (isCustomField(field)) return;
    switch (field.component) {
        case 'Repeater':
        case 'Builder':
            return {
                kind: 'items',
                ...itemChanges(field, change, old.filter(isObject), current.filter(isObject), t, locale),
            };
        case 'Select':
        case 'CheckboxList':
        case 'ToggleButtons':
        case 'TagsInput':
            return choiceChanges(field as Options, change, old, current);
        default:
            return;
    }
}

// The items that one side of a change holds, each with its values.
export function heldItems(
    change: ActivityChange,
    value: unknown,
    t: Translator,
    locale: string,
): ItemChange[] | undefined {
    const parts = changeParts({ ...change, old: null, new: value }, t, locale);
    return parts?.kind === 'items' ? parts.items : undefined;
}

// The titles of the records that a value of the change names.
export function changeOptionLabel({ field, optionLabels }: ActivityChange, value: unknown): OptionLabel | undefined {
    const labels = optionLabels?.[field];
    if (!Array.isArray(labels)) return typeof labels === 'string' ? labels : undefined;
    const labelOf = (item: unknown) => labels.find((option) => option.value === String(item))?.label;
    if (!Array.isArray(value)) return labelOf(value);
    return value.map((item) => ({ value: String(item), label: labelOf(item) ?? String(item) }));
}

// Undefined for the same choices in another order.
function choiceChanges(
    field: Options,
    change: ActivityChange,
    old: unknown[],
    current: unknown[],
): ChangeParts | undefined {
    const without = (items: unknown[], others: unknown[]) => {
        const held = new Set(others.map(String));
        return items.filter((item) => !held.has(String(item))).map((item) => choiceName(field, change, item));
    };
    const [added, removed] = [without(current, old), without(old, current)];
    return added.length + removed.length === 0 ? undefined : { kind: 'choices', added, removed };
}

function choiceName({ options = [], optionGroups = [] }: Options, change: ActivityChange, value: unknown): string {
    const title = changeOptionLabel(change, value);
    if (typeof title === 'string') return title;
    const offered = [...options, ...optionGroups.flatMap((group) => group.options)];
    return offered.find((option) => option.value === String(value))?.label ?? String(value);
}

function itemChanges(
    list: ListField,
    change: ActivityChange,
    old: Item[],
    current: Item[],
    t: Translator,
    locale: string,
) {
    const key = change.itemKeys?.[change.field];
    const pairs = paired(list, key, old, current);
    const items = pairs.flatMap((pair): ItemChange[] => {
        const kind = pair.old && pair.new ? 'changed' : pair.new ? 'added' : 'removed';
        const form = formOf(list, change.field, (pair.new ?? pair.old) as Item);
        const [was, is] = [pair.old, pair.new].map((side) => side && formOf(list, change.field, side).values);
        const changes = fieldChanges(form.fields, { path: form.path, heading: '' }, change, was, is, t, locale);
        if (kind === 'changed' && changes.length === 0) return [];
        const labelled = list.component === 'Repeater' ? (list.itemLabel ?? key) : undefined;
        const label = labelOf(form, labelled, change, locale);
        const at = kind === 'removed' ? pair.oldAt : pair.newAt;
        const name =
            list.component === 'Repeater'
                ? itemHeading(list, at, label?.text, t)
                : t('forms.fields.repeater.numbered', { position: at + 1, label: form.block });
        // The name says the value of the field that it is of.
        return [
            {
                kind,
                name,
                changes: kind === 'changed' ? changes : changes.filter(({ field }) => field !== label?.field),
            },
        ];
    });
    const kept = pairs.filter((pair) => pair.old && pair.new);
    return { items, reordered: kept.some(({ oldAt }, index) => index > 0 && oldAt < kept[index - 1].oldAt) };
}

// Those of the new list in its order, then the removed ones. The equal items are one each, then those of one key. No item
// of a JSON list has one, so there it's those of one label, and the others pair in their order, a block with one of its
// type.
function paired(list: ListField, key: string | undefined, old: Item[], current: Item[]): Pair[] {
    const pairs = current.map((item, newAt): Pair => ({ new: item, oldAt: -1, newAt }));
    const label = list.component === 'Repeater' ? list.itemLabel : undefined;
    const byValue = [...(label ? [(item: Item) => canonical(item[label])] : []), (item: Item) => blockOf(list, item)];
    const alike = [canonical, ...(key === undefined ? byValue : [(item: Item) => String(item[key])])];
    for (const textOf of alike) {
        const left = new Map<string, Pair[]>();
        for (const pair of removed(old, pairs)) {
            const text = textOf(pair.old as Item);
            left.set(text, [...(left.get(text) ?? []), pair]);
        }
        for (const pair of pairs) {
            const other = pair.old ? undefined : left.get(textOf(pair.new as Item))?.shift();
            if (other) [pair.old, pair.oldAt] = [other.old, other.oldAt];
        }
    }
    return [...pairs, ...removed(old, pairs)];
}

function removed(old: Item[], pairs: Pair[]): Pair[] {
    const kept = new Set(pairs.map(({ oldAt }) => oldAt));
    return old.flatMap((item, oldAt) => (kept.has(oldAt) ? [] : [{ old: item, oldAt, newAt: -1 }]));
}

function fieldChanges(
    fields: FormField[],
    at: { path: string; heading: string },
    { itemKeys, optionLabels }: Carried,
    old: Item | undefined,
    current: Item | undefined,
    t: Translator,
    locale: string,
): ActivityChange[] {
    return fields.flatMap((field): ActivityChange[] => {
        const [was, is] = [old?.[field.name] ?? null, current?.[field.name] ?? null];
        const place = `${at.path}${field.name}`;
        const label = `${at.heading}${field.label || field.name}`;
        if (canonical(was) === canonical(is) || (isEmpty(was) && isEmpty(is))) return [];
        if (!isCustomField(field) && field.component === 'RelatedRecord') {
            const inside = { path: `${place}.`, heading: `${label}: ` };
            const [one, other] = [was, is].map((value) => (isObject(value) ? value : undefined));
            return fieldChanges(fieldsOf(field.children), inside, { itemKeys, optionLabels }, one, other, t, locale);
        }
        const change: ActivityChange = {
            field: place,
            label,
            old: was,
            new: is,
            component: field as Component,
            itemKeys,
            optionLabels: titlesOf(field, place, optionLabels, [
                [old, was],
                [current, is],
            ]),
        };
        const parts = changeParts(change, t, locale);
        return parts?.kind === 'items' && parts.items.length === 0 && !parts.reordered ? [] : [change];
    });
}

// Records of two types may share a key, so a polymorphic select keeps the titles of the types that its item held.
function titlesOf(
    field: FormField,
    place: string,
    labels: ActivityChange['optionLabels'],
    sides: [item: Item | undefined, value: unknown][],
): ActivityChange['optionLabels'] {
    const titles = labels?.[place];
    const from = !isCustomField(field) && field.component === 'Select' ? field.optionsFrom : undefined;
    if (typeof from !== 'string' || !Array.isArray(titles)) return labels;
    const isNamed = ({ value, parent }: SelectOption) =>
        sides.some(([item, held]) => value === String(held) && (parent === undefined || parent === item?.[from]));
    return { ...labels, [place]: titles.filter(isNamed) };
}

// Of two fields that write one column, each on a page of its own, the edit page's tells of its changes.
function fieldsOf(components: Component[]): FormField[] {
    const fields = [...shownFields(components), ...shownFields(components, 'edit')];
    return [...new Map(fields.map((field) => [field.name, field])).values()];
}

// An item of a builder holds its block's values under `data`.
function formOf(list: ListField, place: string, item: Item) {
    if (list.component === 'Repeater')
        return { fields: fieldsOf(list.children), values: item, path: `${place}.`, block: '' };
    const type = blockOf(list, item);
    const block = list.blocks.find(({ name }) => name === type);
    return {
        fields: block ? fieldsOf(block.children) : [],
        values: isObject(item.data) ? item.data : {},
        path: `${place}.${type}.`,
        block: block?.label ?? type,
    };
}

function blockOf(list: ListField, { type }: Item): string {
    return list.component === 'Builder' && typeof type === 'string' ? type : '';
}

// What the value of the field of this name reads as.
function labelOf(
    { fields, values, path }: ReturnType<typeof formOf>,
    name: string | undefined,
    carried: Carried,
    locale: string,
) {
    const field = fields.find((one) => one.name === name);
    const value = field && values[field.name];
    if (!field || (typeof value !== 'string' && typeof value !== 'number') || isBlankText(String(value))) return;
    const place = `${path}${field.name}`;
    const titles = titlesOf(field, place, carried.optionLabels, [[values, value]]);
    const change = { field: place, label: '', old: null, new: value, optionLabels: titles };
    return { field: place, text: amountText(field, value, locale) ?? choiceName(field as Options, change, value) };
}

function isEmpty(value: unknown): boolean {
    return value === null || value === '' || (Array.isArray(value) && value.length === 0);
}

// One text for equal values, whatever the order of the names. An absent value is the same as none.
function canonical(value: unknown): string {
    if (Array.isArray(value)) return `[${value.map(canonical).join()}]`;
    if (!isObject(value)) return JSON.stringify(value ?? null);
    const entries = Object.entries(value).filter(([, item]) => item !== null && item !== undefined);
    const texts = entries.map(([name, item]) => `${JSON.stringify(name)}:${canonical(item)}`);
    return `{${texts.sort().join()}}`;
}
