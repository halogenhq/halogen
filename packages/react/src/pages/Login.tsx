import { Head, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import Input from '../components/Input';
import type { Shared } from '../types';

export default function Login() {
    const { halogen } = usePage<Shared>().props;
    const form = useForm({ email: '', password: '', remember: false });
    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post(`${halogen.path}/login`, { onFinish: () => form.reset('password') });
    };
    return (
        <div className="flex min-h-full items-center justify-center bg-zinc-50">
            <Head title={`Sign in · ${halogen.brand}`} />
            <form onSubmit={submit} className="w-full max-w-sm space-y-4 rounded-xl border border-zinc-200 bg-white p-8 shadow-sm">
                <h1 className="text-xl font-semibold">{halogen.brand}</h1>
                <Input label="Email" type="email" value={form.data.email} onChange={(e) => form.setData('email', e.target.value)} error={form.errors.email} autoFocus />
                <Input label="Password" type="password" value={form.data.password} onChange={(e) => form.setData('password', e.target.value)} error={form.errors.password} />
                <button disabled={form.processing} className="w-full rounded-md bg-indigo-600 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50">
                    Sign in
                </button>
            </form>
        </div>
    );
}
