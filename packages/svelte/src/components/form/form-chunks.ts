import { startControls, type Component, type FormPart, type Operation } from '@halogenhq/core';

// The controls that weigh less than a request, which are the text input, the textarea, the checkbox, its list, the radio
// and the toggle, render with the form, as do the light layouts and the content. Every other control, the tabs and the
// wizard load on first use, each from a chunk of its own, as do the entries and the View page's values, so that a form
// loads only what its schema draws. `preload` starts every chunk that a form draws as it mounts, nested ones included,
// so that a field inside a lazy layout doesn't wait for the layout's chunk first.
export const chunks = {
    Select: () => import('@/components/fields/select/select-field.svelte'),
    TreeSelect: () => import('@/components/fields/tree-select.svelte'),
    DateTimePicker: () => import('@/components/fields/date-time-picker/date-time-picker.svelte'),
    DateRangePicker: () => import('@/components/fields/date-range-picker.svelte'),
    TimePicker: () => import('@/components/fields/time-picker.svelte'),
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
    entry: () => import('@/components/entries/entry/entry.svelte'),
    value: () => import('@/components/entries/field-value.svelte'),
} satisfies Partial<Record<FormPart, () => Promise<unknown>>>;

export function preload(components: Component[], operation: Operation): Promise<unknown> {
    return startControls(chunks, components, operation);
}
