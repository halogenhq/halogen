import type { FormDataConvertible } from '@inertiajs/core';
import type { ComponentType } from 'react';
import type { Component, Panel } from './schema.gen';

export * from './schema.gen';

export type ResourceRecord = Record<string, unknown>;

export type Operation = 'create' | 'edit';

/** The props every field in `components/fields` receives. `component` carries the field's own props. */
export type FieldProps = {
    component: Component;
    name: string;
    label: string;
    required: boolean;
    placeholder?: string;
    helperText?: string;
    value: unknown;
    error?: string;
};

/** A module in `components/fields`. `transform` turns the submitted form value into the JSON value sent. */
export type FieldModule = {
    default: ComponentType<FieldProps>;
    transform?: (value: FormDataConvertible) => FormDataConvertible;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
};

export type TableQuery = {
    search: string | null;
    sort: string | null;
    descending: boolean;
    page: number | null;
    perPage: number | null;
    filters: Record<string, string>;
};

export type User = { id: number | string; name?: string; email?: string };

export type SharedData = {
    panel: Panel;
    auth: { user: User | null };
};

export type Toast = { type: 'success' | 'error'; message: string };
