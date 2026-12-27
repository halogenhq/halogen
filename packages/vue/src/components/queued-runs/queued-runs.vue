<script setup lang="ts">
import { isGoing, QUEUED_RUNS, queuedRuns, RUNS_INTERVAL } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { onMounted, watch } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { dismissToast, toast } from '@/lib/toast';
import { usePolling } from '@/lib/use-polling';

// The layout's follower of the user's background runs, each of which has a toast. In a panel that broadcasts, the prop
// is live and each job refreshes it; otherwise the runs reload alone while one of them goes on.
defineOptions({ render: () => null });
const t = useTranslator();
const panel = usePanel();
const page = usePage();
usePolling(
    RUNS_INTERVAL,
    () => ({ only: [QUEUED_RUNS] }),
    () => page.props.queuedRuns?.some(isGoing) === true && !panel.value.broadcasting,
);
const follow = () => queuedRuns.follow(page.props.queuedRuns, { t, panel: panel.value, toast, dismissToast });
onMounted(follow);
watch(() => page.props.queuedRuns, follow);
</script>
