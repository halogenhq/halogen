<script lang="ts">
    import type { PhoneFormat } from '@halogenhq/core';
    import { formatPhone, phoneUri } from '@halogenhq/core/phone';

    // A phone number in `format`, with a link that calls it unless something around it has the click. A text that isn't
    // a number shows as it is.
    let { value, format, linked }: { value: string; format: PhoneFormat; linked: boolean } = $props();
    const number = $derived(formatPhone(value, format));
</script>

{#if !number}
    {value}
{:else if linked}
    <bdi dir="ltr">{number}</bdi>
{:else}
    <a
        href={phoneUri(value)}
        class="relative hit-area rounded-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
    >
        <bdi dir="ltr">{number}</bdi>
    </a>
{/if}
