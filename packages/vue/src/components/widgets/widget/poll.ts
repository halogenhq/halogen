import { defineComponent } from 'vue';
import { useIsLive, usePolling } from '@/lib/use-polling';

export const Poll = defineComponent(
    ({ prop, interval }: { prop: string; interval: number }) => {
        const isLive = useIsLive([prop]);
        usePolling(
            interval,
            () => ({ only: [prop] }),
            () => !isLive.value,
        );
        return () => null;
    },
    { name: 'WidgetPoll', props: ['prop', 'interval'] },
);
