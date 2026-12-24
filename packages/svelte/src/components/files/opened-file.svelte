<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { loadViewer, type FileOpeners } from './use-file-viewer.svelte';

    const FileViewer = lazyPart(loadViewer, 'FileViewer');
</script>

<script lang="ts">
    import Suspense from '@/components/suspense.svelte';

    // The viewer over the files of `useFileViewer`, once one of them has opened.
    let { viewer }: { viewer: FileOpeners } = $props();
</script>

{#if viewer.shown && viewer.files.length > 0}
    <Suspense>
        <!-- A refresh can leave fewer files than there were. -->
        <FileViewer
            files={viewer.files}
            bind:index={
                () => Math.min(viewer.shown?.index ?? 0, viewer.files.length - 1),
                (index) => (viewer.shown = { index, open: true })
            }
            open={viewer.shown.open}
            onClose={() => (viewer.shown = viewer.shown && { ...viewer.shown, open: false })}
            onClosed={() => (viewer.shown = null)}
        />
    </Suspense>
{/if}
