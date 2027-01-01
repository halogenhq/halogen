import { getAppearance, subscribeToAppearance } from '@halogenhq/core';
import { useSnapshot } from '@/lib/use-snapshot.svelte';

export const useAppearance = () =>
    useSnapshot({ subscribe: subscribeToAppearance, getSnapshot: getAppearance }, (appearance) => appearance);
