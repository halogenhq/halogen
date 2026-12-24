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
    Textarea: () => import('@/components/fields/textarea.vue'),
    Select: () => import('@/components/fields/select/select-field.vue'),
    TreeSelect: () => import('@/components/fields/tree-select.vue'),
    DateTimePicker: () => import('@/components/fields/date-time-picker/date-time-picker.vue'),
    DateRangePicker: () => import('@/components/fields/date-range-picker.vue'),
    TimePicker: () => import('@/components/fields/time-picker.vue'),
    CheckboxList: () => import('@/components/fields/checkbox-list.vue'),
    Radio: () => import('@/components/fields/radio.vue'),
    ToggleButtons: () => import('@/components/fields/toggle-buttons.vue'),
    TagsInput: () => import('@/components/fields/tags-input.vue'),
    KeyValue: () => import('@/components/fields/key-value.vue'),
    ColorPicker: () => import('@/components/fields/color-picker.vue'),
    IconPicker: () => import('@/components/fields/icon-picker.vue'),
    PhoneInput: () => import('@/components/fields/phone-input.vue'),
    OneTimeCodeInput: () => import('@/components/fields/one-time-code-input.vue'),
    Slider: () => import('@/components/fields/slider.vue'),
    FileUpload: () => import('@/components/fields/file-upload/file-upload.vue'),
    Repeater: () => import('@/components/fields/repeater/repeater-field.vue'),
    Builder: () => import('@/components/fields/builder/builder-field.vue'),
    // TipTap and ProseMirror, marked and DOMPurify, and CodeMirror bring their weight to these.
    RichEditor: () => import('@/components/fields/rich-editor/rich-editor.vue'),
    MarkdownEditor: () => import('@/components/fields/markdown-editor/markdown-editor.vue'),
    CodeEditor: () => import('@/components/fields/code-editor.vue'),
    Tabs: () => import('@/components/layouts/tabs.vue'),
    Wizard: () => import('@/components/layouts/wizard/wizard.vue'),
    // Only the profile places the user's AI access.
    AiAccess: () => import('@/components/ai-access.vue'),
} satisfies Partial<Record<BuiltinComponent['component'], () => Promise<unknown>>>;
export const entryChunk = () => import('@/components/entries/entry/entry.vue');
export const valueChunk = () => import('@/components/entries/field-value.vue');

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
