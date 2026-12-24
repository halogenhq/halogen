<script lang="ts">
    // A host's component.
    let { read, onclick }: { read: () => number; onclick?: () => void } = $props();
</script>

<button {onclick}>{read()} min read</button>
