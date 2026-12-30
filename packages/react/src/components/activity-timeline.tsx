import {
    type ActivityEntry,
    type ActivityPage,
    type ActivityRestorePreview,
    errorMessage,
    type PanelUser,
    avatarClass,
    initials,
    previewRestore,
    restorableFields,
} from '@halogenhq/core';
import { activityLabel, actorName } from '@halogenhq/core/activity';
import { formatDate } from '@halogenhq/core/formatted-date';
import { InfiniteScroll, Link, usePage } from '@inertiajs/react';
import { ArrowRightIcon, RotateCcwIcon } from 'lucide-react';
import { useState } from 'react';
import { ActivityChanges } from '@/components/activity/activity-changes';
import { EmptyState } from '@/components/patterns/empty-state';
import { Section } from '@/components/patterns/section';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/patterns/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia } from '@/components/ui/item';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { toast } from '@/lib/toast';
import { useIsWriting } from '@/lib/writes';

const RestoreDialog = lazyExport(() => import('@/components/activity/restore-dialog'), 'RestoreDialog');

// Loads as the section scrolls into view, and then a page at a time.
export function ActivitySection({ url }: { url?: string | null }) {
    const t = useTranslator();
    return (
        <Section
            title={t('activity.heading')}
            actions={
                url && (
                    <Button variant="link" size="sm" className="-me-1.75" render={<Link href={url} />}>
                        {t('activity.view_all')}
                        <ArrowRightIcon aria-hidden="true" data-icon="inline-end" className="rtl:rotate-180" />
                    </Button>
                )
            }
        >
            <WhenShown prop="activity" fallback={<Loading />}>
                <Timeline />
            </WhenShown>
        </Section>
    );
}

function Timeline() {
    const t = useTranslator();
    const writing = useIsWriting();
    const activity = usePage<{ activity?: ActivityPage | null }>().props.activity;
    if (!activity?.data.length) return <EmptyState size="compact" title={t('activity.empty')} titleAs="p" />;
    return (
        // Pages through `activity` alone, leaving the page's address as it is.
        <InfiniteScroll
            data="activity"
            as="ol"
            preserveUrl
            onlyNext
            manual={writing}
            className="flex flex-col"
            loading={<Loading />}
        >
            {activity.data.map((entry) => (
                <ActivityItem key={entry.id} entry={entry} />
            ))}
        </InfiniteScroll>
    );
}

function ActivityItem({ entry }: { entry: ActivityEntry }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const date = formatDate(entry.createdAt, {
        format: 'since',
        locale,
        timeZone,
    });
    const source =
        entry.restoredFrom &&
        formatDate(entry.restoredFrom.createdAt, {
            format: 'since',
            locale,
            timeZone,
        });
    const restorable = restorableFields(entry);
    const [preview, setPreview] = useState<ActivityRestorePreview | null>(null);
    const [previewing, setPreviewing] = useState(false);
    // A field that holds its earlier value already stays out of the preview; with none left, a toast says so.
    const restore = async (fields: string[]) => {
        setPreviewing(true);
        try {
            const answer = await previewRestore(entry, fields);
            if (answer.changes.length > 0) setPreview(answer);
            else void toast({ status: 'info', title: t('activity.restore.nothing') });
        } catch (failure) {
            void toast({
                status: 'danger',
                title: errorMessage(failure) ?? t('activity.restore.none'),
            });
        } finally {
            setPreviewing(false);
        }
    };
    return (
        <Item size="sm" render={<li />} className="items-start px-0">
            <ItemMedia>
                <ActorAvatar actor={entry.actor} />
            </ItemMedia>
            <ItemContent className="min-w-0">
                <p className="wrap-anywhere">
                    <span className="font-medium">{actorName(entry, t)}</span>{' '}
                    <span className="text-muted-foreground">{activityLabel(entry, t)}</span>
                </p>
                {date && (
                    <ItemDescription>
                        <time suppressHydrationWarning dateTime={date.machine} title={date.full}>
                            {date.text}
                        </time>
                    </ItemDescription>
                )}
                {source && (
                    <ItemDescription suppressHydrationWarning title={source.full}>
                        {t('activity.restored_from', { time: source.text })}
                    </ItemDescription>
                )}
                <ActivityChanges
                    changes={entry.changes}
                    className="mt-2"
                    // The entry's button restores its one change.
                    onRestore={restorable.length > 1 && !previewing ? (field) => void restore([field]) : undefined}
                />
            </ItemContent>
            {restorable.length > 0 && (
                <ItemActions>
                    <Button variant="outline" size="sm" disabled={previewing} onClick={() => void restore(restorable)}>
                        <RotateCcwIcon aria-hidden="true" data-icon="inline-start" />
                        {t('activity.restore.label')}
                    </Button>
                </ItemActions>
            )}
            {preview && (
                <Suspense>
                    <RestoreDialog entry={entry} preview={preview} onClose={() => setPreview(null)} />
                </Suspense>
            )}
        </Item>
    );
}

function ActorAvatar({ actor }: { actor?: PanelUser | null }) {
    return (
        <Avatar>
            {actor?.avatarUrl && <AvatarImage src={actor.avatarUrl} alt="" />}
            <AvatarFallback className={actor ? avatarClass(actor.name) : undefined}>
                {actor ? initials(actor.name) : ''}
            </AvatarFallback>
        </Avatar>
    );
}

function Loading() {
    return (
        <div aria-busy="true" className="flex flex-col gap-3 py-3">
            {[0, 1].map((row) => (
                <div key={row} className="flex gap-3">
                    <Skeleton className="size-8 rounded-full" />
                    <div className="flex flex-1 flex-col gap-2">
                        <Skeleton className="h-4 w-1/2" />
                        <Skeleton className="h-3 w-1/4" />
                    </div>
                </div>
            ))}
        </div>
    );
}
