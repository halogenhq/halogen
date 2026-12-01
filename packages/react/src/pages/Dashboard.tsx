import { Link, usePage } from '@inertiajs/react';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';

export default function Dashboard() {
    const { panel } = usePage().props;

    return (
        <AppLayout title="Dashboard">
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {panel.navigation.map((resource) => (
                    <Link key={resource.slug} href={`${panel.path}/${resource.slug}`} prefetch>
                        <Card className="transition-colors hover:bg-accent">
                            <CardHeader>
                                <CardTitle>{resource.navigationLabel}</CardTitle>
                                <CardDescription>Manage {resource.pluralModelLabel}</CardDescription>
                            </CardHeader>
                        </Card>
                    </Link>
                ))}
            </div>
        </AppLayout>
    );
}
