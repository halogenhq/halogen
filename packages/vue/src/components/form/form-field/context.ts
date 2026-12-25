import type {
    FieldComponent,
    FileDetailsByPath,
    FileUrls,
    FormStore,
    Operation,
    OptionLabels,
    UploadTarget,
} from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import type { Component } from 'vue';

export type FormFiles = {
    // What the file fields upload for: a resource's form or a schema page's, or an action's modal.
    target: UploadTarget;
    // They show the record's files, download them and say what the viewer shows of them, by field path.
    urls?: FileUrls;
    downloadUrls?: FileUrls;
    details?: FileDetailsByPath;
    // Whom the form is about, whose initials an empty avatar shows.
    person?: string;
};

export type FormContext = {
    // The same object for the form's life.
    store: FormStore;
    // A block's preview shows its values as a View page does.
    operation: Operation;
    // The rich editor loads its mentions and blocks under it.
    resourceUrl: string;
    // The selects and the host's fields whose options the server finds ask for them under it.
    optionsUrl: string;
    // The records that the relationship fields have chosen, by field.
    optionLabels: OptionLabels;
    // By the entry's name.
    entryUrls: Record<string, string>;
    columns: PerSize<number>;
    // A relationship select that ignores the record being edited leaves it out.
    recordKey?: string;
    files?: FormFiles;
    // Starts the ids of the controls: a repeater item's path, such as `members.0.`.
    idPrefix?: string;
    // Starts the fields' paths in the form's schema, which their uploads, option searches and option labels name them
    // by: a repeater's items', such as `speakers.`, or a builder's blocks' of one type, as `sections.sponsor.`, which
    // every item shares.
    fieldPath?: string;
    // A layout around the components puts their fields' labels beside their inputs.
    inlineLabel?: boolean;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Each label of fields fused into one control is for screen readers alone.
    fused?: boolean;
    labelLinks?: Record<string, Component>;
};

export type ListComponent = Extract<FieldComponent, { component: 'Repeater' | 'Builder' }>;

export type BuiltinControl = Exclude<FieldComponent, ListComponent | { component: 'Hidden' }>;

const only = (...names: BuiltinControl['component'][]) => new Set<BuiltinControl['component']>(names);

// These come with the form, frame and all.
export const STATIC = only('TextInput', 'Textarea', 'Checkbox', 'CheckboxList', 'Radio', 'Toggle');
export const GROUPS = only('ToggleButtons', 'KeyValue');
export const EDITORS = only('RichEditor', 'MarkdownEditor', 'CodeEditor');
