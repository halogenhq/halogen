import { translator, type SavedScreen, type ScreensIndexProps, type SharedProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { Link } from '@inertiajs/react';
import { LayoutDashboardIcon, PinIcon, UsersIcon } from 'lucide-react';
import { useId } from 'react';
import { EmptyState } from '@/components/patterns/empty-state';
import { Badge } from '@/components/ui/badge';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from '@/components/ui/item';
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
        <div className="flex flex-col gap-4">
            {own.length > 0 && <Screens screens={own} />}
            {others.length > 0 && (
                <section aria-labelledby="halogen-shared-screens" className="flex flex-col gap-3">
                    <h2 id="halogen-shared-screens" className="text-base font-medium">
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
        <ItemGroup>
            {screens.map((screen) => (
                <div key={screen.id} role="listitem">
                    <Row screen={screen} />
                </div>
            ))}
        </ItemGroup>
    );
}

function Row({ screen }: { screen: SavedScreen }) {
    const t = useTranslator();
    const id = useId();
    const updated = formatDate(screen.updatedAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    return (
        <Item
            variant="outline"
            size="sm"
            render={<Link href={screen.url} aria-labelledby={`${id}-title`} aria-describedby={`${id}-meta`} />}
        >
            {/* The meta wraps under a title that its row would squeeze. */}
            <ItemContent className="min-w-0 basis-48">
                <ItemTitle id={`${id}-title`}>{screen.title}</ItemTitle>
                {screen.description && <ItemDescription>{screen.description}</ItemDescription>}
            </ItemContent>
            <ItemActions id={`${id}-meta`} className="flex-wrap">
                {screen.pinned && (
                    <Badge variant="outline">
                        <PinIcon data-icon="inline-start" aria-hidden="true" />
                        {t('screens.pinned')}
                    </Badge>
                )}
                {screen.isOwn && screen.shared && (
                    <Badge variant="outline">
                        <UsersIcon data-icon="inline-start" aria-hidden="true" />
                        {t('screens.shared')}
                    </Badge>
                )}
                {!screen.isOwn && screen.owner && <span className="text-muted-foreground">{screen.owner.name}</span>}
                {updated && (
                    <time dateTime={updated.machine} title={updated.full} className="text-muted-foreground">
                        {updated.text}
                    </time>
                )}
            </ItemActions>
        </Item>
    );
}

Index.layout = (props: Props & SharedProps): PageLayout => [AppLayout, { title: translator(props)('screens.title') }];
