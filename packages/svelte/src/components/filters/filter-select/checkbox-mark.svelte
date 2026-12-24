<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
</script>

<!-- The option's own state, since the list may show inside a selected tab's panel. -->
<span
    class="flex size-4 shrink-0 items-center justify-center rounded-sm border border-control bg-transparent in-[[role=option][data-selected]]:border-primary in-[[role=option][data-selected]]:bg-primary"
    aria-hidden="true"
>
    <!-- A highlighted option gives all that it holds its own text colour. -->
    <CheckIcon class="hidden size-3.5 stroke-primary-foreground in-[[role=option][data-selected]]:block" />
</span>
