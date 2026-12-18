import { translator, type SavedScreen, type ScreensIndexProps, type SharedProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { Link } from '@inertiajs/react';
import { LayoutDashboardIcon, PinIcon, UsersIcon } from 'lucide-react';
import { EmptyState } from '@/components/patterns/empty-state';
import AppLayout from '@/layouts/app-layout';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = ScreensIndexProps;

// The user's screens, then those that others share, as the server orders them.
export default function Index({ screens }: Props) {
    const t = useTranslator();
    if (screens.length === 0) {
        return (
            <EmptyState
                icon={<LayoutDashboardIcon aria-hidden="true" />}
                title={t('screens.empty')}
                description={t('screens.empty_description')}
            />
        );
    }
    const own = screens.filter((screen) => screen.isOwn);
    const others = screens.filter((screen) => !screen.isOwn);
    return (
        <div className="flex flex-col gap-sections">
            {own.length > 0 && <Screens screens={own} />}
            {others.length > 0 && (
                <section aria-labelledby="halogen-shared-screens" className="flex flex-col gap-3">
                    <h2 id="halogen-shared-screens" className="text-section-title">
                        {t('screens.shared_with_you')}
                    </h2>
                    <Screens screens={others} />
                </section>
            )}
        </div>
    );
}

function Screens({ screens }: { screens: SavedScreen[] }) {
    return (
        <ul className="divide-y rounded-lg border bg-card">
            {screens.map((screen) => (
                <Row key={screen.id} screen={screen} />
            ))}
        </ul>
    );
}

function Row({ screen }: { screen: SavedScreen }) {
    const t = useTranslator();
    const updated = formatDate(screen.updatedAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    return (
        <li className="relative flex flex-wrap items-center gap-x-3 gap-y-1 p-4 text-sm has-focus-visible:outline-2 has-focus-visible:outline-ring">
            {/* The meta wraps under a title that its row would squeeze. */}
            <div className="min-w-0 flex-1 basis-48">
                <Link href={screen.url} className="font-medium outline-none after:absolute after:inset-0">
                    {screen.title}
                </Link>
                {screen.description && <p className="truncate text-muted-foreground">{screen.description}</p>}
            </div>
            <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
                {screen.pinned && (
                    <span className="flex items-center gap-1">
                        <PinIcon aria-hidden="true" className="size-3.5" />
                        {t('screens.pinned')}
                    </span>
                )}
                {screen.isOwn && screen.shared && (
                    <span className="flex items-center gap-1">
                        <UsersIcon aria-hidden="true" className="size-3.5" />
                        {t('screens.shared')}
                    </span>
                )}
                {!screen.isOwn && screen.owner && <span>{screen.owner.name}</span>}
                {updated && (
                    <time dateTime={updated.machine} title={updated.full}>
                        {updated.text}
                    </time>
                )}
            </p>
        </li>
    );
}

Index.layout = (props: Props & SharedProps): PageLayout => [AppLayout, { title: translator(props)('screens.title') }];
