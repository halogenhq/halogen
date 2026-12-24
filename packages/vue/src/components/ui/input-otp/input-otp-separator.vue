<script setup lang="ts">
import { MinusIcon } from '@lucide/vue';
import { OTPInputSeparator } from '@ui-sdk/vue/otp-input';
</script>

<template>
    <OTPInputSeparator class="flex items-center [&_svg:not([class*='size-'])]:size-4"><MinusIcon /></OTPInputSeparator>
</template>
