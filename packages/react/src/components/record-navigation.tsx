import {
    formatNumber,
    listOf,
    recordCacheTag,
    resourceCacheTag,
    withList,
    type RecordNavigation as Neighbours,
    type Resource,
} from '@halogenhq/core';
import { config, Link, router, usePage } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon, type LucideIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { Tip } from '@/components/patterns/tip';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale, usePanel } from '@/lib/panel-context';

type Page = 'view' | 'edit';

type Props = { resource: Resource; page: Page };

// The records before and after the page's in the list that the user came from, on the same page of theirs, and the
// record's place in it. A page that was opened from elsewhere has none.
export function RecordNavigation({ resource, page }: Props) {
    const { url, props } = usePage<{ recordNavigation?: Neighbours | null }>();
    const list = listOf(url);
    if (list === undefined || resource.withoutRecordNavigation) return null;
    return (
        <WhenShown
            prop="recordNavigation"
            eager
            fallback={<Skeleton aria-hidden className="h-control w-20 @lg:w-36" />}
        >
            {props.recordNavigation && (
                <Navigation neighbours={props.recordNavigation} resource={resource} page={page} list={list} />
            )}
        </WhenShown>
    );
}

function Navigation({ neighbours, resource, page, list }: Props & { neighbours: Neighbours; list: string }) {
    const panel = usePanel();
    const t = useTranslator();
    const { formattingLocale } = useLocale();
    const { previous, next, position, total } = neighbours;
    const addressOf = (key: string | null) => {
        if (key === null) return null;
        const record = `${panel.path}/${resource.slug}/${encodeURIComponent(key)}`;
        return withList(page === 'edit' ? `${record}/edit` : record, record, list);
    };
    const links = { previous: addressOf(previous), next: addressOf(next) };
    const binding = (side: 'previous' | 'next', keys: string) => ({
        id: `halogen:${side}-record`,
        label: t(`resources.navigation.${side}`),
        keys,
        isEnabled: () => links[side] !== null,
        run: () => links[side] !== null && router.visit(links[side]),
    });
    useKeyBindings([binding('previous', 'k'), binding('next', 'j')]);
    if (previous === null && next === null) return null;
    const count = (value: number) => formatNumber(value, { locale: formattingLocale }) ?? '';
    const side = (name: 'previous' | 'next', key: string | null, Icon: LucideIcon) => (
        <NeighbourLink
            label={t(`resources.navigation.${name}`)}
            url={links[name]}
            cacheTags={key === null ? [] : [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, key)]}
            Icon={Icon}
        />
    );
    return (
        <nav aria-label={t('resources.navigation.label')} className="flex shrink-0 items-center gap-2">
            {position !== null && (
                <span className="text-sm whitespace-nowrap text-muted-foreground tabular-nums max-sm:sr-only">
                    {total === null
                        ? count(position)
                        : t('resources.navigation.position', { position: count(position), total: count(total) })}
                </span>
            )}
            <ButtonGroup>
                {side('previous', previous, ChevronLeftIcon)}
                {side('next', next, ChevronRightIcon)}
            </ButtonGroup>
        </nav>
    );
}

function NeighbourLink({
    label,
    url,
    cacheTags,
    Icon,
}: {
    label: string;
    url: string | null;
    cacheTags: string[];
    Icon: LucideIcon;
}) {
    return (
        <Tip
            text={label}
            render={
                <Button
                    variant="outline"
                    size="icon"
                    className={cn('size-control', controlSurface)}
                    aria-label={label}
                    disabled={url === null}
                    focusableWhenDisabled
                    render={
                        url === null ? undefined : (
                            <Link
                                href={url}
                                prefetch="click"
                                cacheFor={config.get('prefetch.cacheFor')}
                                cacheTags={cacheTags}
                            />
                        )
                    }
                >
                    <Icon aria-hidden className="rtl:rotate-180" />
                </Button>
            }
        />
    );
}
