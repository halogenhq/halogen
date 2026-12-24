<script module lang="ts">
    // The submit button that creates the record and returns to a blank create form.
    export const ANOTHER = 'another';
</script>

<script lang="ts">
    import type { Attachment } from 'svelte/attachments';
    import type { ButtonSize } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { useTranslator } from '@/lib/i18n';

    let {
        label,
        size,
        edits,
        createsAnother,
        sending,
        processing,
        busy,
        holdSave,
    }: {
        // A wizard may name the save button itself.
        label?: string;
        size: ButtonSize;
        edits: boolean;
        createsAnother: boolean;
        // The button that sent the save, while it runs.
        sending: 'save' | 'another' | null;
        processing: boolean;
        busy: boolean;
        // Runs on the save button's element.
        holdSave: Attachment<HTMLElement>;
    } = $props();
    const t = useTranslator();
</script>

<SubmitButton {@attach holdSave} {size} pending={sending === 'save'} disabled={busy} focusableWhenDisabled={processing}>
    {label ?? t(edits ? 'resources.form.save' : 'resources.form.create')}
</SubmitButton>
{#if createsAnother}
    <SubmitButton name={ANOTHER} {size} variant="outline" pending={sending === 'another'} disabled={busy}>
        {t('resources.form.create_another')}
    </SubmitButton>
{/if}
