<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

// Only a user's View page, for an admin who may revoke their AI access, draws it.
const AiAccess = lazyPart(chunks.AiAccess);
</script>

<script setup lang="ts">
import type { AiAccessState } from '@halogenhq/core';
import { ActivitySection } from '@/components/activity-timeline';
import BrowserSuspense from '@/components/browser-suspense.vue';
import AfterCode from '@/components/record/after-code.vue';

defineProps<{
    aiAccess?: AiAccessState | null;
    hasActivity?: boolean;
    activityUrl?: string | null;
    // The code of the record's entries.
    code: Promise<unknown>;
}>();
</script>

<template>
    <BrowserSuspense v-if="aiAccess || hasActivity">
        <AfterCode :code="code">
            <AiAccess v-if="aiAccess" :state="aiAccess" />
            <ActivitySection v-if="hasActivity" :url="activityUrl" />
        </AfterCode>
    </BrowserSuspense>
</template>
