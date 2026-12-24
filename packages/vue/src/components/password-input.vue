<script setup lang="ts">
import { EyeIcon, EyeOffIcon } from '@lucide/vue';
import { ref } from 'vue';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';

const { revealable, id, invalid } = defineProps<{ revealable: boolean; id: string; invalid: boolean }>();
defineOptions({ inheritAttrs: false });
const t = useTranslator();
const revealed = ref(false);
</script>

<template>
    <InputGroup v-if="revealable">
        <InputGroupInput v-bind="$attrs" :id="id" :type="revealed ? 'text' : 'password'" :aria-invalid="invalid" />
        <InputGroupAddon align="inline-end">
            <InputGroupButton
                size="icon-xs"
                :aria-label="t(revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show')"
                :aria-controls="id"
                :aria-pressed="revealed"
                @click="revealed = !revealed"
            >
                <EyeOffIcon v-if="revealed" />
                <EyeIcon v-else />
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
    <Input v-else v-bind="$attrs" :id="id" type="password" :aria-invalid="invalid" />
</template>
