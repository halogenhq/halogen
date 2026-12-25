<script setup lang="ts">
import { recordActionRun } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { computed } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useActionKeyBindings } from '@/lib/use-action-key-bindings';
import ItemTrigger from './item-trigger.vue';
import type { RecordActionsProps } from './run';

// The built-in Edit and View are links to the record's pages. An action that the policy denies with
// `authorizationNotification` shows the denial as a toast, and doesn't run.
const props = defineProps<RecordActionsProps>();
const t = useTranslator();
const shown = computed(() => recordActionRun(props, t, toast));
useActionKeyBindings(() => actionsOf(props.items), shown);
</script>

<template>
    <div :class="cn('flex items-center justify-end gap-3', props.class)">
        <ItemTrigger
            v-for="(item, index) in items"
            :key="'group' in item ? index : item.name"
            :item="item"
            :shown="shown"
            :view="view"
            :inline="inline"
        />
    </div>
</template>
