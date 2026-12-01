import { useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import Input from '../../components/Input';
import Layout from '../../components/Layout';
import type { Resource, Row, Shared } from '../../types';

export default function Form({ resource, record }: { resource: Resource; record: Row | null }) {
    const { halogen } = usePage<Shared>().props;
    const base = `${halogen.path}/${resource.slug}`;
    const editing = record !== null;
    const fields = resource.fields;
    const form = useForm<Record<string, string>>(
        Object.fromEntries(fields.map((f) => [f.name, f.type === 'password' ? '' : String(record?.[f.name] ?? '')])),
    );

    const submit = (e: FormEvent) => {
        e.preventDefault();
        if (editing) {
            form.transform((data) => Object.fromEntries(Object.entries(data).filter(([k, v]) => !(v === '' && fields.find((f) => f.name === k)?.requiredOn === 'create'))));
            form.patch(`${base}/${record[resource.key]}`);
        } else {
            form.post(base);
        }
    };

    return (
        <Layout title={editing ? `Edit ${resource.label.toLowerCase()}` : `New ${resource.label.toLowerCase()}`}>
            <form onSubmit={submit} className="max-w-xl space-y-4 rounded-xl border border-zinc-200 bg-white p-6">
                {fields.map((f) => (
                    <Input
                        key={f.name}
                        label={f.label}
                        type={f.type}
                        required={f.required && (!editing || f.requiredOn !== 'create')}
                        value={form.data[f.name]}
                        onChange={(e) => form.setData(f.name, e.target.value)}
                        error={form.errors[f.name]}
                    />
                ))}
                <button disabled={form.processing} className="rounded-md bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50">
                    Save
                </button>
            </form>
        </Layout>
    );
}
