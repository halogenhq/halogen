<script lang="ts">
    // Runs a rune module's function alone, in a component of its own.
    let { use }: { use: () => void } = $props();
    // svelte-ignore state_referenced_locally
    use();
</script>
