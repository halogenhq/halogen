import { router } from '@inertiajs/core';
import { isCustomField, shownFields, type FormField } from './components';
import type { FormValues } from './form-values';
import { sameJson } from './json';

// `version` is the record's when the edit began.
type Draft = { version: unknown; values: FormValues };

// The record's route `key` on the edit page, and `new` on the create page.
/** @internal */
export function formDraftKey(slug: string, key?: string): string {
    return `halogen:${slug}:${key ?? 'new'}`;
}

// Drops a draft whose record has changed since. Inertia restores a page's remembered state when the user comes back to
// it through the history, and never after a reload. With the panel's history encryption, the browser keeps it encrypted
// with a key that lives in the tab's session.
/** @internal */
export function restoreDraft(key: string, version: unknown): FormValues | undefined {
    const draft = router.restore<Draft | null>(key);
    return draft && sameJson(draft.version, version ?? null) ? draft.values : undefined;
}

// Leaves out the values of the fields that hold a secret, and forgets the draft with no `values`.
/** @internal */
export function rememberDraft(key: string, fields: FormField[], values: FormValues | null, version: unknown) {
    if (!values) {
        router.remember(null, key);
        return;
    }
    const kept = { ...values };
    for (const field of fields) if (isSecret(field)) delete kept[field.name];
    router.remember({ version: version ?? null, values: kept } satisfies Draft, key);
}

// A password, an upload, whose token stands for a file that the user chose, and a repeater, a builder or a related
// record that holds one. A host's field keeps its value, as its JSON is its own.
export function isSecret(field: FormField): boolean {
    if (isCustomField(field)) return false;
    switch (field.component) {
        case 'TextInput':
            return field.type === 'password';
        case 'FileUpload':
            return true;
        case 'Repeater':
        case 'RelatedRecord':
            return shownFields(field.children).some(isSecret);
        case 'Builder':
            return field.blocks.some((block) => shownFields(block.children).some(isSecret));
        default:
            return false;
    }
}
