<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // What the Display button opens, the layout, the sort, the group and the columns, loads as it first opens.
    const DataTableDisplay = lazyPart(
        () => import('@/components/table/data-table-display/data-table-display.svelte'),
        'DataTableDisplay',
    );
</script>

<script lang="ts">
    import Settings2Icon from '@lucide/svelte/icons/settings-2';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import type { DisplayProps } from '@/components/table/data-table-display';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let {
        class: className,
        display,
        sheet,
        viewsMenu,
    }: {
        display: DisplayProps;
        // A phone's window shows it as a bottom sheet.
        sheet: boolean;
        class?: string;
        viewsMenu?: Snippet;
    } = $props();

    const t = useTranslator();
</script>

<Popover presentation={sheet ? 'sheet' : 'popover'}>
    <PopoverTrigger>
        {#snippet render({ props })}
            <Button class={cn('@max-md/list:w-8 @max-md/list:px-0', className)} variant="outline" {...props}>
                <Settings2Icon aria-hidden="true" />
                <span class="@max-md/list:sr-only">{t('table.display')}</span>
            </Button>
        {/snippet}
    </PopoverTrigger>
    <PopoverContent class="responsive-dialog w-96 max-w-(--available-width) p-4" align="end">
        <Suspense>
            <DataTableDisplay {...display} {viewsMenu} />
            {#snippet fallback()}
                <Skeleton class="h-32 w-full" aria-hidden="true" />
            {/snippet}
        </Suspense>
    </PopoverContent>
</Popover>
