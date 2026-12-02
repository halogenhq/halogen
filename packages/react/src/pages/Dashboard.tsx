import { Link, usePage } from '@inertiajs/react';
import { Card, CardHeader, CardTitle } from '@/components/ui/card';
import { linkCacheTags } from '@/lib/cache-tags';

export default function Dashboard() {
    const { panel } = usePage().props;

    return (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {panel.navigation
                .flatMap((group) => group.items)
                .map((item) => (
                    <Link key={item.url} href={item.url} prefetch cacheTags={linkCacheTags(panel.path, item.url)}>
                        <Card className="transition-colors hover:bg-accent">
                            <CardHeader>
                                <CardTitle>{item.label}</CardTitle>
                            </CardHeader>
                        </Card>
                    </Link>
                ))}
        </div>
    );
}

Dashboard.layout = { title: 'Dashboard' };
