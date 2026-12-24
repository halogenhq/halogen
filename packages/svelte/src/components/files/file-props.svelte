<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { FILE_PROPS } from './file-refresh';

    let { value, children }: { value: readonly string[] | null; children: Snippet } = $props();
    setContext(FILE_PROPS, {
        get current() {
            return value;
        },
    });
</script>

{@render children()}
