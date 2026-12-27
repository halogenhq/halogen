<script lang="ts">
    import { FileInputTrigger } from '@ui-sdk/svelte/file-input';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let {
        id,
        label,
        replacing = false,
        invalid,
        ariaDescribedBy,
        onBlur,
    }: {
        id: string;
        label: string;
        replacing?: boolean;
        invalid?: boolean;
        ariaDescribedBy?: string;
        onBlur?: () => void;
    } = $props();
    const t = useTranslator();
    const word = $derived(t(replacing ? 'forms.fields.file_upload.replace' : 'forms.fields.file_upload.browse'));
</script>

<FileInputTrigger
    {id}
    aria-label={`${label}: ${word}`}
    aria-invalid={invalid}
    aria-describedby={ariaDescribedBy}
    onblur={onBlur}
>
    {#snippet render({ props })}
        {#if replacing}
            <Button {...props} type="button" variant="outline" size="sm">
                {word}
            </Button>
        {:else}
            <!-- In a sentence, the zone's edge says that it's invalid, and a thin ring keeps off the words. -->
            <Button
                {...props}
                type="button"
                variant="link"
                class="h-auto p-0 underline focus-visible:ring-2 aria-invalid:border-transparent aria-invalid:not-focus-visible:ring-0"
            >
                {word}
            </Button>
        {/if}
    {/snippet}
</FileInputTrigger>
