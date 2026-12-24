import {
    isBuiltin,
    isContent,
    isEntry,
    isLayout,
    isPresented,
    type BuiltinComponent,
    type Component,
    type Operation,
} from '@halogenhq/core';

// A text input, a checkbox and a toggle, the light layouts and the content render with the form. Every other control,
// the tabs and the wizard load on first use, each from a chunk of its own, as do the entries and the View page's values,
// so that a form loads only what its schema draws: the login form, a text input and a checkbox, loads none of them.
// `preload` starts every chunk that a form draws as it mounts, nested ones included, so that a field inside a lazy
// layout doesn't wait for the layout's chunk first.
export const chunks = {
    Textarea: () => import('@/components/fields/textarea.svelte'),
    Select: () => import('@/components/fields/select/select-field.svelte'),
    TreeSelect: () => import('@/components/fields/tree-select.svelte'),
    DateTimePicker: () => import('@/components/fields/date-time-picker/date-time-picker.svelte'),
    DateRangePicker: () => import('@/components/fields/date-range-picker.svelte'),
    TimePicker: () => import('@/components/fields/time-picker.svelte'),
    CheckboxList: () => import('@/components/fields/checkbox-list.svelte'),
    Radio: () => import('@/components/fields/radio.svelte'),
    ToggleButtons: () => import('@/components/fields/toggle-buttons.svelte'),
    TagsInput: () => import('@/components/fields/tags-input.svelte'),
    KeyValue: () => import('@/components/fields/key-value.svelte'),
    ColorPicker: () => import('@/components/fields/color-picker.svelte'),
    IconPicker: () => import('@/components/fields/icon-picker.svelte'),
    PhoneInput: () => import('@/components/fields/phone-input.svelte'),
    OneTimeCodeInput: () => import('@/components/fields/one-time-code-input.svelte'),
    Slider: () => import('@/components/fields/slider.svelte'),
    FileUpload: () => import('@/components/fields/file-upload/file-upload.svelte'),
    Repeater: () => import('@/components/fields/repeater/repeater-field.svelte'),
    Builder: () => import('@/components/fields/builder/builder-field.svelte'),
    // TipTap and ProseMirror, marked and DOMPurify, and CodeMirror bring their weight to these.
    RichEditor: () => import('@/components/fields/rich-editor/rich-editor.svelte'),
    MarkdownEditor: () => import('@/components/fields/markdown-editor/markdown-editor.svelte'),
    CodeEditor: () => import('@/components/fields/code-editor.svelte'),
    Tabs: () => import('@/components/layouts/tabs.svelte'),
    Wizard: () => import('@/components/layouts/wizard/wizard.svelte'),
    // Only the profile places the user's AI access.
    AiAccess: () => import('@/components/ai-access.svelte'),
} satisfies Partial<Record<BuiltinComponent['component'], () => Promise<unknown>>>;
export const entryChunk = () => import('@/components/entries/entry/entry.svelte');
export const valueChunk = () => import('@/components/entries/field-value.svelte');

// On a View page, a field that shows its value loads the values' chunk rather than its control's. The promise settles
// once every chunk has loaded or failed.
export function preload(components: Component[], operation: Operation): Promise<unknown> {
    const started: Promise<unknown>[] = [];
    for (const component of components) {
        if (!isBuiltin(component)) continue;
        if (isEntry(component)) started.push(entryChunk());
        else if (operation === 'view' && !isLayout(component) && !isContent(component) && isPresented(component))
            started.push(valueChunk());
        else if (Object.hasOwn(chunks, component.component))
            started.push(chunks[component.component as keyof typeof chunks]());
        if ('children' in component) started.push(preload(component.children, operation));
        if (component.component === 'Builder')
            for (const block of component.blocks) started.push(preload(block.children, operation));
    }
    return Promise.allSettled(started);
}
