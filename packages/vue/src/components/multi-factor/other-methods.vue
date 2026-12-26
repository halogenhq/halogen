<script lang="ts">
import { FingerprintIcon, MailIcon, SmartphoneIcon, type LucideIcon } from '@lucide/vue';

// Of each built-in provider. A host's provider shows its label alone.
const ICONS = new Map<string, LucideIcon>([
    ['app', SmartphoneIcon],
    ['email', MailIcon],
    ['passkey', FingerprintIcon],
]);
</script>

<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ON_CARD, WRAPS } from '@/components/auth-link';
import { Button } from '@/components/patterns/button';
import { FieldSeparator } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

const { url, providers, inPlace } = defineProps<{
    url: string;
    providers: { id: string; label: string }[];
    // Whether the page that shows them takes the choice, in place of a visit to `url`.
    inPlace?: boolean;
}>();
const emit = defineEmits<{ choose: [provider: string] }>();
const t = useTranslator();
const methodUrl = (id: string) => `${url}?${new URLSearchParams({ provider: id })}`;
</script>

<template>
    <nav v-if="providers.length > 0" :aria-label="t('auth.multi_factor.challenge.methods')" class="flex flex-col gap-4">
        <FieldSeparator :class="ON_CARD">{{ t('auth.multi_factor.challenge.methods') }}</FieldSeparator>
        <div class="flex flex-col gap-2">
            <Button
                v-for="{ id, label } in providers"
                :key="id"
                variant="outline"
                :class="WRAPS"
                @click="emit('choose', id)"
            >
                <template v-if="!inPlace" #render="{ props, children }">
                    <Link :href="methodUrl(id)" replace v-bind="props">
                        <component :is="children" />
                    </Link>
                </template>
                <component :is="ICONS.get(id)" v-if="ICONS.has(id)" aria-hidden="true" />
                {{ label }}
            </Button>
        </div>
    </nav>
</template>
