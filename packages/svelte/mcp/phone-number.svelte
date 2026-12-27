<script lang="ts">
    // Takes the place of the panel's in the card, which shows a number as it is stored rather than bring the numbering
    // plan of every country.
    let { value }: { value: string } = $props();
</script>

<bdi dir="ltr">{value}</bdi>
