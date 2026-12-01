export type Column = { name: string; label: string; sortable: boolean; searchable: boolean };
export type Field = { name: string; label: string; type: 'text' | 'email' | 'password'; required: boolean; requiredOn?: 'create' };
export type Filter = { name: string; label: string; type: 'ternary' };
export type Resource = { slug: string; label: string; pluralLabel: string; key: string; columns: Column[]; fields: Field[]; filters: Filter[] };
export type Row = Record<string, unknown>;
export type Paginator = { data: Row[]; current_page: number; last_page: number; per_page: number; total: number };
export type QuerySpec = { search: string | null; sort: string | null; descending: boolean; page: number | null; filters: Record<string, string> };
export type Shared = { halogen: { path: string; navigation: Resource[] } };
