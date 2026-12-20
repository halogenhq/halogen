import {
    formatNumber,
    recordCacheTag,
    resourceCacheTag,
    withList,
    type RecordNavigation,
    type Resource,
} from '@halogenhq/core';
import { config, Link, router } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon, type LucideIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { SharedTips, Tip } from '@/components/patterns/tip';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale, usePanel } from '@/lib/panel-context';

type Props = { neighbours: RecordNavigation; resource: Resource; page: 'view' | 'edit'; list: string };

// The links of `RecordNavigation`, whose code loads for a page that a list led to.
export function RecordNeighbours({ neighbours, resource, page, list }: Props) {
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
    // One tooltip of both links, outside the button group, which rounds its last part.
    return (
        <SharedTips>
            <nav aria-label={t('resources.navigation.label')} className="flex items-center gap-2">
                {position !== null && (
                    <span className="text-sm whitespace-nowrap text-muted-foreground tabular-nums @max-lg:sr-only">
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
        </SharedTips>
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
            type="label"
            render={
                <Button
                    variant="outline"
                    size="icon"
                    className={cn('size-control', controlSurface)}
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
