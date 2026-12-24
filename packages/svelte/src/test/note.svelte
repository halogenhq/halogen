<script lang="ts">
    import type { RenderHookProps } from '@halogenhq/core';

    let { props }: RenderHookProps<{ text: string }> = $props();
</script>

<p>{props.text}</p>
