import { Head, Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { Shared } from '../types';
import Toaster from './Toaster';

export default function Layout({ title, actions, children }: { title: string; actions?: ReactNode; children: ReactNode }) {
    const { halogen } = usePage<Shared>().props;
    return (
        <div className="flex min-h-screen bg-zinc-50 text-zinc-900">
            <Head title={`${title} · ${halogen.brand}`} />
            <Toaster />
            <aside className="w-56 shrink-0 border-r border-zinc-200 bg-white p-4">
                <Link href={halogen.path} className="mb-6 block text-lg font-semibold">{halogen.brand}</Link>
                <nav className="space-y-1">
                    {halogen.navigation.map((r) => (
                        <Link key={r.slug} href={`${halogen.path}/${r.slug}`} className="block rounded px-2 py-1.5 text-sm hover:bg-zinc-100">
                            {r.pluralLabel}
                        </Link>
                    ))}
                </nav>
                <button onClick={() => router.post(`${halogen.path}/logout`)} className="mt-6 text-sm text-zinc-500 hover:text-zinc-900">
                    Sign out
                </button>
            </aside>
            <main className="flex-1 p-8">
                <div className="mb-6 flex items-center justify-between">
                    <h1 className="text-2xl font-semibold">{title}</h1>
                    {actions}
                </div>
                {children}
            </main>
        </div>
    );
}
