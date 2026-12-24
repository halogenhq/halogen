<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const RestoreDialog = lazyPart(() => import('@/components/activity/restore-dialog.svelte'), 'RestoreDialog');
</script>

<script lang="ts">
    import {
        avatarClass,
        errorMessage,
        initials,
        previewRestore,
        restorableFields,
        type ActivityEntry,
        type ActivityRestorePreview,
    } from '@halogenhq/core';
    import { activityLabel, actorName } from '@halogenhq/core/activity';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import RotateCcwIcon from '@lucide/svelte/icons/rotate-ccw';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
    import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia } from '@/components/ui/item';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import ActivityChanges from './activity-changes.svelte';

    let { entry }: { entry: ActivityEntry } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const since = (text: string) =>
        formatDate(text, { format: 'since', locale: locale.current, timeZone: timeZone.current });
    const date = $derived(since(entry.createdAt));
    const source = $derived(entry.restoredFrom && since(entry.restoredFrom.createdAt));
    const restorable = $derived(restorableFields(entry));
    let preview = $state.raw<ActivityRestorePreview | null>(null);
    let previewing = $state(false);

    // A field that holds its earlier value already stays out of the preview; with none left, a toast says so.
    async function restore(fields: string[]) {
        previewing = true;
        try {
            const answer = await previewRestore(entry, fields);
            if (answer.changes.length > 0) preview = answer;
            else void toast({ status: 'info', title: t('activity.restore.nothing') });
        } catch (failure) {
            void toast({ status: 'danger', title: errorMessage(failure) ?? t('activity.restore.none') });
        } finally {
            previewing = false;
        }
    }
</script>

<Item size="sm" class="items-start px-0">
    {#snippet render({ props, children })}<li {...props}>{@render children?.()}</li>{/snippet}
    <ItemMedia>
        <Avatar>
            {#if entry.actor?.avatarUrl}<AvatarImage src={entry.actor.avatarUrl} alt="" />{/if}
            <AvatarFallback class={entry.actor ? avatarClass(entry.actor.name) : undefined}>
                {entry.actor ? initials(entry.actor.name) : ''}
            </AvatarFallback>
        </Avatar>
    </ItemMedia>
    <ItemContent class="min-w-0">
        <p class="wrap-anywhere">
            <span class="font-medium">{actorName(entry, t)}</span>
            <span class="text-muted-foreground">{activityLabel(entry, t)}</span>
        </p>
        {#if date}
            <ItemDescription><time datetime={date.machine} title={date.full}>{date.text}</time></ItemDescription>
        {/if}
        {#if source}
            <ItemDescription title={source.full}>
                {t('activity.restored_from', { time: source.text })}
            </ItemDescription>
        {/if}
        <!-- The entry's button restores its one change. -->
        <ActivityChanges
            changes={entry.changes}
            class="mt-2"
            onRestore={restorable.length > 1 && !previewing ? (field) => void restore([field]) : undefined}
        />
    </ItemContent>
    {#if restorable.length > 0}
        <ItemActions>
            <Button variant="outline" size="sm" disabled={previewing} onclick={() => void restore(restorable)}>
                <RotateCcwIcon aria-hidden="true" data-icon="inline-start" />
                {t('activity.restore.label')}
            </Button>
        </ItemActions>
    {/if}
    {#if preview}
        <Suspense><RestoreDialog {entry} {preview} onClose={() => (preview = null)} /></Suspense>
    {/if}
</Item>
