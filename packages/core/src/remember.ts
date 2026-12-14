import { router } from '@inertiajs/core';
import { isCustomField, type FormField } from './components';
import { shownFields, type FormStoreValues } from './form-store';
import { sameJson } from './json';

/** A form's unsaved values, and the version of the record they were edited from. */
type Draft = { version: unknown; values: FormStoreValues };

/**
 * The key that the resource `slug`'s form remembers its draft under: the record's route `key` on the edit page, and
 * `new` on the create page.
 */
export function formDraftKey(slug: string, key?: string): string {
    return `halogen:${slug}:${key ?? 'new'}`;
}

/**
 * The draft that the page's entry in the browser's history remembers under `key`, unless the record has changed since
 * it was edited, as its `version` tells. Inertia restores a page's remembered state when the user comes back to it
 * through the history, and never after a reload. With the panel's history encryption (D12), the browser keeps it
 * encrypted with a key that lives in the tab's session.
 */
export function restoreDraft(key: string, version: unknown): FormStoreValues | undefined {
    const draft = router.restore<Draft | null>(key);
    return draft && sameJson(draft.version, version ?? null) ? draft.values : undefined;
}

/**
 * Remembers `values` as the draft under `key`, edited from the record's `version`, in the page's entry in the browser's
 * history, without the values of `fields` that hold a secret; or with no `values`, forgets the draft.
 */
export function rememberDraft(key: string, fields: FormField[], values: FormStoreValues | null, version: unknown) {
    if (!values) {
        router.remember(null, key);
        return;
    }
    const kept = { ...values };
    for (const field of fields) if (isSecret(field)) delete kept[field.name];
    router.remember({ version: version ?? null, values: kept } satisfies Draft, key);
}

/**
 * Whether a field's value is never remembered: a password, a file field's upload, whose token stands for a file that
 * the user chose, and a repeater or builder that holds one. A host's field keeps its value, as its JSON is its own.
 */
export function isSecret(field: FormField): boolean {
    if (isCustomField(field)) return false;
    switch (field.component) {
        case 'TextInput':
            return field.type === 'password';
        case 'FileUpload':
            return true;
        case 'Repeater':
            return shownFields(field.children).some(isSecret);
        case 'Builder':
            return field.blocks.some((block) => shownFields(block.children).some(isSecret));
        default:
            return false;
    }
}
