import type { Panel } from './schema.gen';

export * from './components';
export * from './schema.gen';

export type ResourceRecord = Record<string, unknown>;

/**
 * The props of a field in `components/fields`: its built-in's props, the value it starts with (the record's,
 * or the field's `default` on the create page) and the field's error.
 */
export type FieldProps<C> = {
    component: C;
    value: unknown;
    error?: string;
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

export type FlashToast = { type: 'success' | 'error'; message: string };

export type BreadcrumbItem = { title: string; href?: string };
