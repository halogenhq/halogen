import { isCustomField, shownFields, type FormField } from './components';
import { movedPaths } from './form-patches';
import type { FormValues } from './form-values';
import { isObject, sameJson } from './json';

// A move of a list's items while a save ran, as `movedPaths` reads it.
export type ItemMove = { list: string; from: number[] };

type Json = Record<string, unknown>;

// The member of an item in a JSON column that names the stored item whose passwords the server left out. It is a hash
// of what the item holds, so a save that changes the item changes it, and it tells of no identity.
const ITEM_KEY = '_key';

type Saved = {
    // The items as sent and as saved, by the path that the save sent each at.
    items: Map<string, { sent: Json; saved: Json }>;
    // The files' stored paths and URLs, by the upload's token.
    files: Map<string, string>;
};

// The fields `names` of `kept`, whose values the user changed while their save ran. Each item starts over from the item
// as saved, which `moves` leaves elsewhere, but for the fields that the user changed in it, and the uploads take their
// stored files.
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
            pairImages(images(sent), images(saved), found);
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
    return Object.fromEntries(Object.entries(item).filter(([name]) => name !== ITEM_KEY && !names.has(name)));
}

// The items sent with a record's key are the saved ones of that key, and the rest are new ones or a JSON column's: a
// clone among them, which has the key of the item it copies. A save that left one of these out, or added its own, pairs
// none of them.
function pairItems(field: FormField, sent: unknown, saved: unknown): [number, { sent: Json; saved: Json }][] {
    if (!Array.isArray(sent) || !Array.isArray(saved)) return [];
    const left: unknown[] = [...saved];
    const seen: Json[] = [];
    const pairs: [number, { sent: Json; saved: Json }][] = [];
    const created: [number, Json][] = [];
    for (const [index, item] of sent.entries()) {
        if (!isObject(item)) return [];
        const keys = keysOf(field, item);
        if (Object.keys(keys).length === 0 || seen.some((other) => sameJson(other, keys))) {
            created.push([index, item]);
            continue;
        }
        seen.push(keys);
        const at = left.findIndex((other) => isObject(other) && sameJson(keysOf(field, other), keys));
        if (at === -1) continue;
        pairs.push([index, { sent: item, saved: left.splice(at, 1)[0] as Json }]);
    }
    if (created.length !== left.length || !left.every(isObject)) return pairs;
    const inOrder = created.length === 1 || keepsOrder(field, left);
    for (const [at, [index, item]] of created.entries()) {
        const found = inOrder ? left[at] : onlyCopy(field, item, created, left);
        if (found) pairs.push([index, { sent: item, saved: found }]);
    }
    return pairs;
}

// Related records without an order column come back in the order of their keys, which is the items' own only when the
// database counts them up.
function keepsOrder(field: FormField, saved: Json[]): boolean {
    if (isCustomField(field) || field.component !== 'Repeater' || !field.withoutReordering) return true;
    return saved.every((item) => Object.values(keysOf(field, item)).every((key) => typeof key === 'number'));
}

// The saved item that holds what `item` was sent with, when neither has a twin.
function onlyCopy(field: FormField, item: Json, created: [number, Json][], saved: Json[]): Json | undefined {
    const { fields } = formOf(field, item);
    const compared = fields.filter((child) => !isCustomField(child) && !holdsFiles(child)).map(({ name }) => name);
    const isCopy = (one: Json, other: Json) => compared.every((name) => sameJson(one[name], other[name]));
    const copies = saved.filter((other) => isCopy(item, other));
    const twins = created.filter(([, other]) => isCopy(item, other));
    return copies.length === 1 && twins.length === 1 ? copies[0] : undefined;
}

// A save changes these fields' values: an upload's token to its path, and a new item's lack of a key to one.
function holdsFiles({ component }: FormField): boolean {
    switch (component) {
        case 'FileUpload':
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'RelatedRecord':
        case 'Repeater':
        case 'Builder':
            return true;
        default:
            return false;
    }
}

function pairFiles(sent: unknown[], saved: unknown[], { files }: Saved): void {
    if (sent.length !== saved.length) return;
    for (const [index, token] of sent.entries()) {
        const stored = saved[index];
        if (typeof token === 'string' && typeof stored === 'string' && token && token !== stored)
            files.set(token, stored);
    }
}

// An editor's image names its file by `id`, or by the address alone.
type ImageFile = { id?: unknown; src?: unknown };

function pairImages(sent: ImageFile[], saved: ImageFile[], found: Saved): void {
    if (sent.length !== saved.length) return;
    for (const [index, image] of sent.entries()) {
        pairFiles([image.id], [saved[index].id], found);
        pairFiles([image.src], [saved[index].src], found);
    }
}

// The images in the order that HTML, Markdown or a document holds them.
function images(content: unknown): ImageFile[] {
    if (typeof content === 'string') {
        return Array.from(
            content.matchAll(/<img\b((?:"[^"]*"|[^">])*)>|!\[(?:\\.|[^\]\\])*\]\(([^\s)]*)/g),
            ([, html, markdown]) =>
                html === undefined
                    ? { src: markdown }
                    : { id: /\sdata-id="([^"]*)"/.exec(html)?.[1], src: /\ssrc="([^"]*)"/.exec(html)?.[1] },
        );
    }
    if (Array.isArray(content)) return content.flatMap(images);
    if (!isObject(content)) return [];
    if (content.type === 'image' && isObject(content.attrs)) return [content.attrs];
    return images(content.content);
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
    const pair = found.items.get(origins[path]);
    // The item is another record's once the user chose one.
    const isSaved = !!pair && sameJson(keysOf(field, item), keysOf(field, pair.sent));
    const sent = isSaved ? formOf(field, pair.sent).values : {};
    const next = { ...(isSaved ? formOf(field, pair.saved).values : values) };
    for (const child of fields) {
        const { name } = child;
        if (!(name in values) || (name in next && name in sent && sameJson(values[name], sent[name]))) continue;
        next[name] = adopt(child, `${path}${at}.${name}`, values[name], origins, found);
    }
    return at ? { ...item, data: next } : next;
}
