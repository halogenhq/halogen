<script lang="ts">
    import { formDraftKey, recordKey, restoreDraft } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { useBrowserState } from '@/lib/use-hydrated.svelte';
    import DraftedForm from './drafted-form.svelte';
    import type { ResourceFormProps } from './props';

    // A locked form, whose record the server refuses to save, shows no save button, binds no shortcut, never autosaves
    // and validates nothing, so that its wizard moves between steps freely. A collaborative field's edits start no
    // autosave: its shared draft keeps them, and only a save publishes them. A save that the network fails goes again
    // once the browser is back online, which the record's version keeps from overwriting a later save. A live form tells
    // the others the field that its user is in, never its value, and another user's save reloads the record alone, whose
    // changes go into the fields that the user left alone.
    let props: ResourceFormProps = $props();
    const draftKey = untrack(() =>
        formDraftKey(props.resource.slug, props.record && recordKey(props.resource, props.record)),
    );
    const draft = useBrowserState(
        () => undefined,
        () => restoreDraft(draftKey, props.record?.$version),
    );
</script>

<!-- The form starts over from the record's values as its draft goes, and from the draft as it comes, once the server's
page has hydrated. -->
{#key draft.current ? 'draft' : 'record'}
    <DraftedForm {...props} draft={draft.current} {draftKey} onDiscard={() => (draft.current = undefined)} />
{/key}
