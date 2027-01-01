import { getAppearance, subscribeToAppearance } from '@halogenhq/core';
import { useSnapshot } from '@/lib/use-snapshot';

export const useAppearance = () =>
    useSnapshot({ subscribe: subscribeToAppearance, getSnapshot: getAppearance }, (appearance) => appearance);
