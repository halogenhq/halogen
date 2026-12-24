<script lang="ts">
import type { KeyBinding } from '@/lib/use-key-bindings';

export type Listed = Pick<KeyBinding, 'id' | 'label' | 'keys' | 'onRow'>;
</script>

<script setup lang="ts">
import { useId } from 'vue';
import ShortcutKeys from './shortcut-keys.vue';

const { heading, bindings, onRow } = defineProps<{
    heading: string;
    bindings: Listed[];
    // Says where a record's own shortcut runs.
    onRow?: string;
}>();
const id = useId();
</script>

<template>
    <section :aria-labelledby="id" class="flex flex-col gap-1">
        <h3 :id="id" class="text-xs font-medium text-muted-foreground">{{ heading }}</h3>
        <dl class="flex flex-col">
            <div
                v-for="binding in bindings"
                :key="binding.id"
                class="flex min-h-8 items-center justify-between gap-4 border-b border-border last:border-b-0"
            >
                <dt class="flex flex-col">
                    {{ binding.label }}
                    <span v-if="binding.onRow" class="text-xs text-muted-foreground">{{ onRow }}</span>
                </dt>
                <dd>
                    <span class="flex flex-wrap justify-end gap-2">
                        <ShortcutKeys v-for="keys in binding.keys.split(' ')" :key="keys" :binding="keys" />
                    </span>
                </dd>
            </div>
        </dl>
    </section>
</template>
