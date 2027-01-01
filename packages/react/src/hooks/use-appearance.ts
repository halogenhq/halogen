import { getAppearance, subscribeToAppearance } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

export const useAppearance = () => useSyncExternalStore(subscribeToAppearance, getAppearance, () => 'system' as const);
