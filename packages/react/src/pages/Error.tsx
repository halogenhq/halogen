import { Head, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { useTranslator, type MessageKey } from '@/lib/i18n';

const titles: Record<number, MessageKey> = {
    403: 'errors.forbidden',
    404: 'errors.not_found',
    419: 'errors.page_expired',
    429: 'errors.too_many_requests',
    500: 'errors.server_error',
    503: 'errors.service_unavailable',
};

export default function Error({ error }: { error: { status: number; message: string } }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const title = t(titles[error.status] ?? 'errors.error');

    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-2 p-6 text-center">
            <Head title={title} />
            <p className="text-sm font-medium text-muted-foreground">{error.status}</p>
            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
            <p className="text-muted-foreground">{error.message}</p>
            <Button variant="outline" className="mt-4" render={<Link href={panel?.path ?? '/'} />}>
                {t('errors.actions.dashboard')}
            </Button>
        </div>
    );
}
