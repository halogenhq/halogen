export type Column = {
    name: string;
    label: string;
    sortable: boolean;
    searchable: boolean;
    toggleable: boolean;
    type?: 'text' | 'datetime';
};

export type Field = {
    name: string;
    label: string;
    type: 'text' | 'email' | 'password';
    required: boolean;
    hiddenOn?: 'create' | 'edit';
};

export type Filter = { name: string; label: string; type: 'ternary' };

export type Resource = {
    slug: string;
    modelLabel: string;
    pluralModelLabel: string;
    navigationLabel: string;
    navigationIcon?: string;
    recordKey: string;
    recordTitleAttribute?: string;
    columns: Column[];
    fields: Field[];
    filters: Filter[];
};

export type ResourceRecord = Record<string, unknown>;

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
    panel: { path: string; brand: string; loginField: string; navigation: Resource[] };
    auth: { user: User | null };
};

export type Toast = { type: 'success' | 'error'; message: string };
