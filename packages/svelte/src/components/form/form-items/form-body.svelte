<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Only a form with translatable fields shows it.
    const LocaleSwitcher = lazyPart(() => import('@/components/form/locale-switcher.svelte'), 'LocaleSwitcher');
</script>

<script lang="ts">
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import FormFields from './form-fields.svelte';

    let props: { context: FormContext; fillsPage?: boolean; autofocus?: string; row?: boolean } = $props();
    const store = untrack(() => props.context.store);
    const translates = useFormSelector(store, (form) => form.locales !== undefined);
</script>

{#if translates.current}
    <!-- The translatable fields show one content locale at a time, which the switcher above them picks. -->
    <div class="flex flex-col gap-3 sm:gap-5">
        <Suspense>
            <LocaleSwitcher {store} inAddress={props.fillsPage} />
            {#snippet fallback()}<Skeleton class="h-8 w-48" />{/snippet}
        </Suspense>
        <FormFields {...props} />
    </div>
{:else}
    <FormFields {...props} />
{/if}
