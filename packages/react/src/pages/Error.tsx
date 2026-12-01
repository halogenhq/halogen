import { Head, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';

const titles: Record<number, string> = {
    403: 'Forbidden',
    404: 'Not found',
    419: 'Page expired',
    429: 'Too many requests',
    500: 'Server error',
    503: 'Service unavailable',
};

export default function Error({ error }: { error: { status: number; message: string } }) {
    const { panel } = usePage().props;
    const title = titles[error.status] ?? 'Error';

    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-2 p-6 text-center">
            <Head title={title} />
            <p className="text-sm font-medium text-muted-foreground">{error.status}</p>
            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
            <p className="text-muted-foreground">{error.message}</p>
            <Button variant="outline" className="mt-4" render={<Link href={panel?.path ?? '/'} />}>
                Go to dashboard
            </Button>
        </div>
    );
}
