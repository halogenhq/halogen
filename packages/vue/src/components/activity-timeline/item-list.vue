<script lang="ts">
// The rest of a longer list waits behind a button.
const SHOWN_ITEMS = 10;
const ONLY = { changed: undefined, added: 'new', removed: 'old' } as const;
</script>

<script setup lang="ts">
import type { ItemChange } from '@halogenhq/core/activity';
import { computed } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ChangeDetail from './change-detail.vue';
import ChangeDisclosure from './change-disclosure.vue';

defineOptions({ name: 'ItemList' });

// The items under what each is named. `held` lists the items of one value, which no write added.
const { items, held = false } = defineProps<{ items: ItemChange[]; held?: boolean }>();
const t = useTranslator();
const rest = computed(() => items.slice(SHOWN_ITEMS));
</script>

<template>
    <ul v-if="items.length > 0" class="grid gap-2">
        <li
            v-for="({ kind, name, changes }, index) in items.slice(0, SHOWN_ITEMS)"
            :key="index"
            :class="cn('min-w-0', kind === 'removed' && 'text-muted-foreground')"
        >
            <p class="wrap-anywhere">
                {{ held || kind === 'changed' ? name : t(`activity.items.${kind}`, { name }) }}
            </p>
            <dl v-if="changes.length > 0" class="mt-0.5 grid gap-0.5 border-s ps-3">
                <div
                    v-for="change in changes"
                    :key="change.field"
                    class="flex min-w-0 flex-wrap items-baseline gap-x-2"
                >
                    <dt class="text-muted-foreground">{{ change.label }}</dt>
                    <dd class="min-w-0"><ChangeDetail :change="change" :only="ONLY[kind]" /></dd>
                </div>
            </dl>
        </li>
    </ul>
    <ChangeDisclosure v-if="rest.length > 0" :label="t('activity.items.more', { count: rest.length })">
        <ItemList :items="rest" :held="held" />
    </ChangeDisclosure>
</template>
