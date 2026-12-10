import {
    isBuiltin,
    isContent,
    isEntry,
    isLayout,
    isPresented,
    type AnyComponent,
    type BuiltinComponent,
    type Operation,
} from '@halogenhq/core';
import { lazy, type ComponentType } from 'react';

// A text input, a textarea, a checkbox and a toggle, the light layouts and the content render with the form. Every
// other control, the tabs and the wizard load on first use, each from a chunk of its own, as do the entries and the
// View page's values, so that a form loads only what its schema draws: the login form, a text input and a checkbox,
// loads none of them. `preload` starts every chunk that a form draws as it mounts, nested ones included, so that a
// field inside a lazy layout doesn't wait for the layout's chunk first.
export const chunks = {
    Select: () => import('@/components/fields/select'),
    TreeSelect: () => import('@/components/fields/tree-select'),
    DateTimePicker: () => import('@/components/fields/date-time-picker'),
    DateRangePicker: () => import('@/components/fields/date-range-picker'),
    TimePicker: () => import('@/components/fields/time-picker'),
    CheckboxList: () => import('@/components/fields/checkbox-list'),
    Radio: () => import('@/components/fields/radio'),
    ToggleButtons: () => import('@/components/fields/toggle-buttons'),
    TagsInput: () => import('@/components/fields/tags-input'),
    KeyValue: () => import('@/components/fields/key-value'),
    ColorPicker: () => import('@/components/fields/color-picker'),
    OneTimeCodeInput: () => import('@/components/fields/one-time-code-input'),
    Slider: () => import('@/components/fields/slider'),
    FileUpload: () => import('@/components/fields/file-upload'),
    Repeater: () => import('@/components/fields/repeater'),
    Builder: () => import('@/components/fields/builder'),
    // TipTap and ProseMirror, marked and DOMPurify, and CodeMirror bring their weight to these.
    RichEditor: () => import('@/components/fields/rich-editor'),
    MarkdownEditor: () => import('@/components/fields/markdown-editor'),
    CodeEditor: () => import('@/components/fields/code-editor'),
    Tabs: () => import('@/components/layouts/tabs'),
    Wizard: () => import('@/components/layouts/wizard'),
    // Only the profile places the user's AI access.
    AiAccess: () => import('@/components/ai-access'),
} satisfies Partial<Record<BuiltinComponent['component'], () => Promise<unknown>>>;
export const entryChunk = () => import('@/components/entries/entry');
export const valueChunk = () => import('@/components/entries/field-value');

/** The component that `load`'s module exports as `name`, loaded on first use. */
export function lazyExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(
    load: () => Promise<M>,
    name: K,
) {
    return lazy(() => load().then((module) => ({ default: module[name] })));
}

/**
 * Starts loading the chunk of each component among `components` and their children that renders from a chunk of its
 * own: on a View page, a field that shows its value loads the values' chunk rather than its control's.
 */
export function preload(components: AnyComponent[], operation: Operation) {
    for (const component of components) {
        if (!isBuiltin(component)) continue;
        if (isEntry(component)) void entryChunk();
        else if (operation === 'view' && !isLayout(component) && !isContent(component) && isPresented(component))
            void valueChunk();
        else if (Object.hasOwn(chunks, component.component)) void chunks[component.component as keyof typeof chunks]();
        if ('children' in component) preload(component.children, operation);
        if (component.component === 'Builder') for (const block of component.blocks) preload(block.children, operation);
    }
}
