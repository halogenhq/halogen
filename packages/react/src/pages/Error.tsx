import { Head, Link, usePage } from '@inertiajs/react';
import type { Shared } from '../types';

const titles: Record<number, string> = { 403: 'Forbidden', 404: 'Not found', 419: 'Page expired', 429: 'Too many requests', 500: 'Server error', 503: 'Unavailable' };

export default function Error({ error }: { error: { status: number; message: string } }) {
    const { halogen } = usePage<Partial<Shared>>().props;
    const title = titles[error.status] ?? 'Error';
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 text-zinc-900">
            <Head title={title} />
            <div className="text-center">
                <p className="text-sm font-semibold text-indigo-600">{error.status}</p>
                <h1 className="mt-2 text-2xl font-semibold">{title}</h1>
                <p className="mt-2 text-zinc-500">{error.message}</p>
                <Link href={halogen?.path ?? '/'} className="mt-6 inline-block text-sm text-indigo-600">Back to dashboard</Link>
            </div>
        </div>
    );
}
