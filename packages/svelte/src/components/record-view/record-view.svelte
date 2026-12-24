<script lang="ts">
    import FileProps from '@/components/files/file-props.svelte';
    import { FORM_FILES, RECORD_FILES } from '@/components/files/file-refresh';
    import type { RecordViewProps } from './place';
    import ReadOnlyForm from './read-only-form.svelte';
    import RecordInfolist from './record-infolist.svelte';

    // Without an infolist, the form shows read-only, each field's value as an entry would, and nothing submits.
    let { fillsPage = true, after, ...props }: RecordViewProps = $props();
    const infolist = $derived(props.resource.infolist);
</script>

<FileProps value={fillsPage ? (infolist ? RECORD_FILES : FORM_FILES) : null}>
    {#if infolist}
        <RecordInfolist {...props} {infolist} {fillsPage} {after} />
    {:else}
        <ReadOnlyForm {...props} {fillsPage} />
        {@render after?.()}
    {/if}
</FileProps>
