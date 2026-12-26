<script module lang="ts">
    // The submit button that creates the record and returns to a blank create form.
    export const ANOTHER = 'another';
</script>

<script lang="ts">
    import type { SaveButton } from '@halogenhq/core';
    import type { Attachment } from 'svelte/attachments';
    import SaveButtons from '@/components/form/save-buttons.svelte';
    import type { ButtonSize } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { useTranslator } from '@/lib/i18n';

    let {
        label,
        size,
        edits,
        createsAnother,
        saveButtons,
        sent,
        processing,
        busy,
        onPress,
        holdSave,
    }: {
        // A wizard may name the save button itself.
        label?: string;
        size: ButtonSize;
        edits: boolean;
        createsAnother: boolean;
        saveButtons: SaveButton[];
        // What sent the save, while it runs.
        sent: 'save' | 'another' | SaveButton | null;
        processing: boolean;
        busy: boolean;
        onPress: (button: SaveButton, element: HTMLElement) => void;
        // Runs on the save button's element.
        holdSave: Attachment<HTMLElement>;
    } = $props();
    const t = useTranslator();
</script>

<SubmitButton {@attach holdSave} {size} pending={sent === 'save'} disabled={busy} focusableWhenDisabled={processing}>
    {label ?? t(edits ? 'resources.form.save' : 'resources.form.create')}
</SubmitButton>
{#if createsAnother}
    <SubmitButton name={ANOTHER} {size} variant="outline" pending={sent === 'another'} disabled={busy}>
        {t('resources.form.create_another')}
    </SubmitButton>
{/if}
<SaveButtons
    buttons={saveButtons}
    {size}
    sent={typeof sent === 'object' ? sent?.name : undefined}
    disabled={busy}
    {onPress}
/>
