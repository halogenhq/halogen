import { isCustomField, shownFields, type FormField } from './components';
import { movedPaths } from './form-patches';
import type { FormValues } from './form-values';
import { isObject, sameJson } from './json';

// A move of a list's items while a save ran, as `movedPaths` reads it.
export type ItemMove = { list: string; from: number[] };

type Json = Record<string, unknown>;

type Saved = {
    // The items as sent and as saved, by the path that the save sent each at.
    items: Map<string, { sent: Json; saved: Json }>;
    // The files' stored paths and URLs, by the upload's token.
    files: Map<string, string>;
};

// The fields `names` of `kept`, whose values the user changed while their save ran, with what only the server knew: the
// key of each item that the save created, on the item that `moves` leaves it at, and the stored files of the uploads.
export function withSavedItems({
    fields,
    names,
    sent,
    saved,
    kept,
    moves,
}: {
    fields: FormField[];
    names: string[];
    sent: FormValues;
    saved: FormValues;
    kept: FormValues;
    moves: ItemMove[];
}): FormValues {
    const found: Saved = { items: new Map(), files: new Map() };
    const changed = fields.filter(({ name }) => names.includes(name));
    for (const field of changed) compare(field, field.name, sent[field.name], saved[field.name], found);
    if (found.items.size === 0 && found.files.size === 0) return kept;
    let origins = Object.fromEntries([...found.items.keys()].map((path) => [path, path]));
    for (const { list, from } of moves) origins = movedPaths(origins, list, from);
    const next = { ...kept };
    for (const field of changed) {
        next[field.name] = adopt(field, field.name, kept[field.name], origins, found) as FormValues[string];
    }
    return next;
}

function compare(field: FormField, path: string, sent: unknown, saved: unknown, found: Saved): void {
    if (isCustomField(field)) return;
    switch (field.component) {
        case 'FileUpload':
            pairFiles([sent].flat(), [saved].flat(), found);
            return;
        case 'RichEditor':
        case 'MarkdownEditor':
            pairFiles(sources(sent), sources(saved), found);
            return;
        case 'RelatedRecord':
            if (isObject(sent) && isObject(saved)) compareItem(field, path, sent, saved, found);
            return;
        case 'Repeater':
        case 'Builder':
            for (const [index, item] of pairItems(field, sent, saved)) {
                compareItem(field, `${path}.${index}`, item.sent, item.saved, found);
            }
    }
}

function compareItem(field: FormField, path: string, sent: Json, saved: Json, found: Saved): void {
    found.items.set(path, { sent, saved });
    const { fields, values, at } = formOf(field, sent);
    const theirs = formOf(field, saved).values;
    for (const child of fields)
        compare(child, `${path}${at}.${child.name}`, values[child.name], theirs[child.name], found);
}

// An item of a builder holds its block's values under `data`.
function formOf(field: FormField, item: Json): { fields: FormField[]; values: Json; at: string } {
    if (isCustomField(field)) return { fields: [], values: item, at: '' };
    if (field.component === 'Builder') {
        const block = field.blocks.find(({ name }) => name === item.type);
        return {
            fields: block ? shownFields(block.children) : [],
            values: isObject(item.data) ? item.data : {},
            at: '.data',
        };
    }
    const children = field.component === 'Repeater' || field.component === 'RelatedRecord' ? field.children : [];
    return { fields: shownFields(children), values: item, at: '' };
}

// What an item holds beside its fields' values, which is its record's key.
function keysOf(field: FormField, item: Json): Json {
    const names = new Set(formOf(field, item).fields.map(({ name }) => name));
    if (!isCustomField(field) && field.component === 'Builder') return {};
    return Object.fromEntries(Object.entries(item).filter(([name]) => !names.has(name)));
}

// The items sent with a key are the saved ones of that key, and the new ones the rest, in their order. A save that left
// one out, or added its own, pairs no new item.
function pairItems(field: FormField, sent: unknown, saved: unknown): [number, { sent: Json; saved: Json }][] {
    if (!Array.isArray(sent) || !Array.isArray(saved)) return [];
    const left: unknown[] = [...saved];
    const pairs: [number, { sent: Json; saved: Json }][] = [];
    const created: [number, Json][] = [];
    for (const [index, item] of sent.entries()) {
        if (!isObject(item)) return [];
        const keys = keysOf(field, item);
        if (Object.keys(keys).length === 0) {
            created.push([index, item]);
            continue;
        }
        const at = left.findIndex((other) => isObject(other) && sameJson(keysOf(field, other), keys));
        if (at === -1) continue;
        pairs.push([index, { sent: item, saved: left.splice(at, 1)[0] as Json }]);
    }
    if (created.length !== left.length || !left.every(isObject)) return pairs;
    return [
        ...pairs,
        ...created.map(([index, item], at): (typeof pairs)[number] => [index, { sent: item, saved: left[at] as Json }]),
    ];
}

function pairFiles(sent: unknown[], saved: unknown[], { files }: Saved): void {
    if (sent.length !== saved.length) return;
    for (const [index, token] of sent.entries()) {
        const stored = saved[index];
        if (typeof token === 'string' && typeof stored === 'string' && token && token !== stored)
            files.set(token, stored);
    }
}

// The addresses of an editor's images, in the order that HTML, Markdown or a document holds them.
function sources(content: unknown): string[] {
    if (typeof content === 'string') {
        return Array.from(
            content.matchAll(/\ssrc="([^"]*)"|!\[(?:\\.|[^\]\\])*\]\(([^\s)]*)/g),
            ([, html, markdown]) => html ?? markdown,
        );
    }
    if (Array.isArray(content)) return content.flatMap(sources);
    if (!isObject(content)) return [];
    return Object.entries(content).flatMap(([name, value]) =>
        name === 'src' && typeof value === 'string' ? [value] : typeof value === 'string' ? [] : sources(value),
    );
}

function withFiles(value: unknown, files: Map<string, string>): unknown {
    if (typeof value === 'string') {
        let shown = value;
        for (const [token, stored] of files) if (shown.includes(token)) shown = shown.split(token).join(stored);
        return shown;
    }
    if (Array.isArray(value)) return value.map((item) => withFiles(item, files));
    if (!isObject(value)) return value;
    return Object.fromEntries(Object.entries(value).map(([name, item]) => [name, withFiles(item, files)]));
}

function adopt(field: FormField, path: string, value: unknown, origins: Record<string, string>, found: Saved): unknown {
    if (isCustomField(field)) return value;
    switch (field.component) {
        case 'FileUpload':
        case 'RichEditor':
        case 'MarkdownEditor':
            return withFiles(value, found.files);
        case 'RelatedRecord':
            return isObject(value) ? adoptItem(field, path, value, origins, found) : value;
        case 'Repeater':
        case 'Builder':
            if (!Array.isArray(value)) return value;
            return value.map((item, index) =>
                isObject(item) ? adoptItem(field, `${path}.${index}`, item, origins, found) : item,
            );
        default:
            return value;
    }
}

function adoptItem(field: FormField, path: string, item: Json, origins: Record<string, string>, found: Saved): Json {
    const { fields, values, at } = formOf(field, item);
    const next = { ...values };
    for (const child of fields) {
        if (child.name in next)
            next[child.name] = adopt(child, `${path}${at}.${child.name}`, next[child.name], origins, found);
    }
    const whole = at ? { ...item, data: next } : next;
    const pair = found.items.get(origins[path]);
    // The item is another record's once the user chose one.
    if (!pair || !sameJson(keysOf(field, item), keysOf(field, pair.sent))) return whole;
    return { ...whole, ...keysOf(field, pair.saved) };
}
