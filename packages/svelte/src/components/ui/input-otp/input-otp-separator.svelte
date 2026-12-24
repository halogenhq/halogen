<script lang="ts">
    import MinusIcon from '@lucide/svelte/icons/minus';
    import { OTPInputSeparator as OTPInputSeparatorPrimitive } from '@ui-sdk/svelte/otp-input';
    import type { ComponentProps } from 'svelte';

    let props: ComponentProps<typeof OTPInputSeparatorPrimitive> = $props();
</script>

<OTPInputSeparatorPrimitive class="flex items-center [&_svg:not([class*='size-'])]:size-4" {...props}>
    <MinusIcon />
</OTPInputSeparatorPrimitive>
