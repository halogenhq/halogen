import { keepPageOnRefusal, type Dashboard } from '@halogenhq/core';
import { arrangeDashboard, resetDashboard, type LayoutChange } from '@halogenhq/core/dashboard-layout';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { toastErrors } from '@/lib/writes';

export function useArranging(dashboard: () => Dashboard) {
    const refusal = { onError: toastErrors, onHttpException: keepPageOnRefusal(useTranslator(), toast) };
    return {
        arrange: (change: LayoutChange) => arrangeDashboard(dashboard, change, refusal),
        reset: () => resetDashboard(dashboard, refusal),
    };
}
