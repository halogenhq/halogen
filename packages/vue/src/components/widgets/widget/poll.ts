import { defineComponent } from 'vue';
import { usePolling } from '@/lib/use-polling';

export const Poll = defineComponent(
    ({ prop, interval }: { prop: string; interval: number }) => {
        usePolling(interval, () => ({ only: [prop] }), true);
        return () => null;
    },
    { name: 'WidgetPoll', props: ['prop', 'interval'] },
);
