import {
    type ActivityChange,
    type ActivityEntry,
    type ActivityPage,
    type ActivityRestorePreview,
    errorMessage,
    type FieldComponent,
    isPresented,
    type PanelUser,
    initials,
    previewRestore,
    restorableFields,
} from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { InfiniteScroll, Link, usePage } from '@inertiajs/react';
import { ArrowRightIcon, RotateCcwIcon } from 'lucide-react';
import { useState } from 'react';
import { FieldValue } from '@/components/entries/field-value';
import { controlSurface } from '@/components/fields/control-state';
import { Section } from '@/components/patterns/section';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { toast } from '@/lib/toast';
import { useIsWriting } from '@/lib/writes';

const RestoreDialog = lazyExport(() => import('@/components/activity/restore-dialog'), 'RestoreDialog');

// In characters. A longer value shows behind a toggle.
const LONG_TEXT = 120;

// Loads as the section scrolls into view, and then a page at a time.
export function ActivitySection({ url }: { url?: string | null }) {
    const t = useTranslator();
    return (
        <Section
            title={t('activity.heading')}
            actions={
                url && (
                    <Link
                        href={url}
                        className="relative hit-area inline-flex items-center gap-1 text-sm text-primary-text link-underline"
                    >
                        {t('activity.view_all')}
                        <ArrowRightIcon aria-hidden="true" className="size-4 rtl:rotate-180" />
                    </Link>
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
    if (!activity?.data.length) return <p className="text-sm text-muted-foreground">{t('activity.empty')}</p>;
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
        <li className="flex gap-3 border-b py-3 last:border-b-0">
            <ActorAvatar actor={entry.actor} />
            <div className="min-w-0 flex-1">
                <div className="flex items-start gap-2">
                    <div className="min-w-0 flex-1">
                        <p className="text-sm">
                            <span className="font-medium">{actorName(entry, t)}</span>{' '}
                            <span className="text-muted-foreground">{activityLabel(entry, t)}</span>
                        </p>
                        {date && (
                            <time
                                suppressHydrationWarning
                                dateTime={date.machine}
                                title={date.full}
                                className="block text-xs text-muted-foreground"
                            >
                                {date.text}
                            </time>
                        )}
                        {source && (
                            <p suppressHydrationWarning title={source.full} className="text-xs text-muted-foreground">
                                {t('activity.restored_from', { time: source.text })}
                            </p>
                        )}
                    </div>
                    {restorable.length > 0 && (
                        <Button
                            variant="outline"
                            size="sm"
                            className={cn('h-control-sm', controlSurface)}
                            disabled={previewing}
                            onClick={() => void restore(restorable)}
                        >
                            <RotateCcwIcon aria-hidden="true" data-icon="inline-start" />
                            {t('activity.restore.label')}
                        </Button>
                    )}
                </div>
                <ActivityChanges
                    changes={entry.changes}
                    className="mt-2"
                    // The entry's button restores its one change.
                    onRestore={restorable.length > 1 && !previewing ? (field) => void restore([field]) : undefined}
                />
            </div>
            {preview && <RestoreDialog entry={entry} preview={preview} onClose={() => setPreview(null)} />}
        </li>
    );
}

// With the client that acted as them: "Minh Nguyen via Claude".
export function actorName(entry: ActivityEntry, t: ReturnType<typeof useTranslator>): string {
    const name = entry.actor?.name ?? t('activity.system');
    switch (entry.origin?.kind) {
        case 'mcp':
            return entry.origin.client ? t('activity.via', { name, client: entry.origin.client }) : name;
        case 'api':
            return t('activity.via_api', { name });
        case 'assistant':
            return t('activity.via_assistant', { name });
        default:
            return name;
    }
}

// With a bulk run's record count.
export function activityLabel(entry: ActivityEntry, t: ReturnType<typeof useTranslator>): string {
    return entry.batchSize == null ? entry.label : t('activity.batch', { label: entry.label, count: entry.batchSize });
}

function ActorAvatar({ actor }: { actor?: PanelUser | null }) {
    return (
        <Avatar className="size-8 shrink-0 rounded-lg">
            {actor?.avatarUrl && <AvatarImage src={actor.avatarUrl} alt="" className="rounded-lg" />}
            <AvatarFallback className="rounded-lg text-foreground">{actor ? initials(actor.name) : ''}</AvatarFallback>
        </Avatar>
    );
}

// Each value is formatted as the record's View page formats the field. One that the model keeps secret reads "changed".
export function ActivityChanges({
    changes,
    className,
    onRestore,
}: {
    changes: ActivityChange[];
    className?: string;
    // Restores one change, which the timeline offers on each that the viewer may restore.
    onRestore?: (field: string) => void;
}) {
    const t = useTranslator();
    if (changes.length === 0) return null;
    return (
        <dl className={cn('grid gap-2 text-sm', className)}>
            {changes.map((change) => (
                // The gap keeps a value clear of the restore button above it, as WCAG 2.5.8 asks of a small target.
                <div key={change.field} className={cn('min-w-0', onRestore && 'grid gap-1')}>
                    <dt className="flex items-center gap-1 text-xs font-medium text-muted-foreground">
                        {change.label}
                        {onRestore && change.restorable && (
                            <Button
                                variant="ghost"
                                size="icon-xs"
                                aria-label={t('activity.restore.field', {
                                    label: change.label,
                                })}
                                title={t('activity.restore.field', { label: change.label })}
                                onClick={() => onRestore(change.field)}
                            >
                                <RotateCcwIcon aria-hidden="true" />
                            </Button>
                        )}
                    </dt>
                    <dd className="min-w-0">
                        {change.masked ? (
                            <span className="text-muted-foreground italic">{t('activity.changed')}</span>
                        ) : isLong(change) ? (
                            <Collapsible>
                                <CollapsibleTrigger className="text-sm text-primary-text link-underline">
                                    {t('activity.show_change')}
                                </CollapsibleTrigger>
                                <CollapsibleContent className="mt-1 grid gap-1">
                                    <Value change={change} value={change.old} old />
                                    <Value change={change} value={change.new} />
                                </CollapsibleContent>
                            </Collapsible>
                        ) : (
                            <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                                <Value change={change} value={change.old} old />
                                <ArrowRightIcon
                                    aria-hidden="true"
                                    className="size-3.5 text-muted-foreground rtl:rotate-180"
                                />
                                <Value change={change} value={change.new} />
                            </span>
                        )}
                    </dd>
                </div>
            ))}
        </dl>
    );
}

function isLong(change: ActivityChange): boolean {
    switch (change.component?.component) {
        case 'Textarea':
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
        case 'KeyValue':
            return true;
        default:
            return [change.old, change.new].some((value) => typeof value === 'string' && value.length > LONG_TEXT);
    }
}

function Value({ change, value, old = false }: { change: ActivityChange; value: unknown; old?: boolean }) {
    const shown = <ChangeValue change={change} value={value} />;
    return old ? (
        <del className="min-w-0 text-muted-foreground decoration-muted-foreground/60">{shown}</del>
    ) : (
        <ins className="min-w-0 no-underline">{shown}</ins>
    );
}

// A value of a change, as the record's View page formats its field.
export function ChangeValue({ change, value }: { change: ActivityChange; value: unknown }) {
    const t = useTranslator();
    const field = change.component as FieldComponent | undefined;
    if (value === null || value === undefined || value === '') {
        return <span className="text-muted-foreground italic">{t('activity.empty_value')}</span>;
    }
    if (field && isPresented(field)) return <FieldValue component={{ ...field, hiddenLabel: true }} value={value} />;
    return <span className="wrap-anywhere">{typeof value === 'string' ? value : JSON.stringify(value)}</span>;
}

function Loading() {
    return (
        <div aria-busy="true" className="flex flex-col gap-3 py-3">
            {[0, 1].map((row) => (
                <div key={row} className="flex gap-3">
                    <Skeleton className="size-8 rounded-lg" />
                    <div className="flex flex-1 flex-col gap-2">
                        <Skeleton className="h-4 w-1/2" />
                        <Skeleton className="h-3 w-1/4" />
                    </div>
                </div>
            ))}
        </div>
    );
}
