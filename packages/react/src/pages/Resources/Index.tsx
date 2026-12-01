import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import Layout from '../../components/Layout';
import type { Paginator, QuerySpec, Resource, Shared } from '../../types';

type Props = { resource: Resource; records: Paginator; query: QuerySpec; can_create: boolean };

export default function Index({ resource, records, query, can_create }: Props) {
    const { halogen } = usePage<Shared>().props;
    const base = `${halogen.path}/${resource.slug}`;
    const [search, setSearch] = useState(query.search ?? '');

    const visit = (changes: Partial<Record<string, string | number | undefined>>) => {
        const params: Record<string, string | number | undefined> = {
            search: query.search ?? undefined,
            sort: query.sort ? `${query.descending ? '-' : ''}${query.sort}` : undefined,
            page: query.page ?? undefined,
            ...Object.fromEntries(Object.entries(query.filters).map(([k, v]) => [`filter[${k}]`, v])),
            ...changes,
        };
        router.get(base, Object.fromEntries(Object.entries(params).filter(([, v]) => v !== undefined && v !== '')), {
            preserveState: true,
            replace: true,
        });
    };

    useEffect(() => {
        if (search === (query.search ?? '')) return;
        const timer = setTimeout(() => visit({ search, page: undefined }), 300);
        return () => clearTimeout(timer);
    }, [search]);

    const sortBy = (column: string) =>
        visit({ sort: query.sort === column && !query.descending ? `-${column}` : column, page: undefined });

    return (
        <Layout
            title={resource.pluralLabel}
            actions={can_create && (
                <Link href={`${base}/create`} className="rounded-md bg-indigo-600 px-3 py-2 text-sm font-medium text-white hover:bg-indigo-500">
                    New {resource.label.toLowerCase()}
                </Link>
            )}
        >
            <div className="mb-4 flex gap-3">
                <input
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                    placeholder="Search…"
                    className="w-72 rounded-md border border-zinc-300 px-3 py-2 text-sm"
                />
                {resource.filters.map((f) => (
                    <select
                        key={f.name}
                        value={query.filters[f.name] ?? ''}
                        onChange={(e) => visit({ [`filter[${f.name}]`]: e.target.value || undefined, page: undefined })}
                        className="rounded-md border border-zinc-300 px-3 py-2 text-sm"
                    >
                        <option value="">{f.label}: all</option>
                        <option value="1">{f.label}: yes</option>
                        <option value="0">{f.label}: no</option>
                    </select>
                ))}
            </div>
            <div className="overflow-hidden rounded-xl border border-zinc-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-zinc-200 bg-zinc-50 text-zinc-500">
                        <tr>
                            {resource.columns.map((c) => (
                                <th key={c.name} className="px-4 py-3 font-medium">
                                    {c.sortable ? (
                                        <button onClick={() => sortBy(c.name)} className="hover:text-zinc-900">
                                            {c.label} {query.sort === c.name ? (query.descending ? '↓' : '↑') : ''}
                                        </button>
                                    ) : (
                                        c.label
                                    )}
                                </th>
                            ))}
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {records.data.map((row) => {
                            const key = String(row[resource.key]);
                            return (
                                <tr key={key} className="border-b border-zinc-100 last:border-0">
                                    {resource.columns.map((c) => (
                                        <td key={c.name} className="px-4 py-3">{String(row[c.name] ?? '—')}</td>
                                    ))}
                                    <td className="space-x-3 px-4 py-3 text-right">
                                        <Link href={`${base}/${key}/edit`} className="text-indigo-600">Edit</Link>
                                        <button
                                            onClick={() => confirm('Delete this record?') && router.delete(`${base}/${key}`, { preserveScroll: true })}
                                            className="text-red-600"
                                        >
                                            Delete
                                        </button>
                                    </td>
                                </tr>
                            );
                        })}
                        {records.data.length === 0 && (
                            <tr>
                                <td colSpan={resource.columns.length + 1} className="px-4 py-8 text-center text-zinc-500">No records found.</td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <div className="mt-4 flex items-center justify-between text-sm text-zinc-500">
                <span>{records.total} total · page {records.current_page} of {Math.max(records.last_page, 1)}</span>
                <div className="space-x-2">
                    <button disabled={records.current_page <= 1} onClick={() => visit({ page: records.current_page - 1 })} className="rounded border px-3 py-1 disabled:opacity-40">
                        Previous
                    </button>
                    <button disabled={records.current_page >= records.last_page} onClick={() => visit({ page: records.current_page + 1 })} className="rounded border px-3 py-1 disabled:opacity-40">
                        Next
                    </button>
                </div>
            </div>
        </Layout>
    );
}
