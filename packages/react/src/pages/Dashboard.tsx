import { Link, usePage } from '@inertiajs/react';
import Layout from '../components/Layout';
import type { Shared } from '../types';

export default function Dashboard() {
    const { halogen } = usePage<Shared>().props;
    return (
        <Layout title="Dashboard">
            <div className="grid grid-cols-3 gap-4">
                {halogen.navigation.map((r) => (
                    <Link key={r.slug} href={`${halogen.path}/${r.slug}`} className="rounded-xl border border-zinc-200 bg-white p-6 hover:border-indigo-400">
                        {r.pluralLabel}
                    </Link>
                ))}
            </div>
        </Layout>
    );
}
