import type { ScreenPartData, ScreenPartView } from '@halogenhq/core';
import { screenPartData } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { computed, onMounted, ref, shallowRef, watch } from 'vue';

type PartState = { data?: ScreenPartData; loading: boolean; failed: boolean };

// A part's data loads once it shows, and again when the screen comes anew, as a refresh brings it. A table's page, sort,
// search and filters go with the request, and it shows what it has while the next one loads.
export function usePartData(part: () => ScreenPartView, params: () => ListParams | undefined) {
    const state = shallowRef<PartState>({ loading: true, failed: false });
    const reads = ref(0);
    const query = computed(() => JSON.stringify(params() ?? {}));
    onMounted(() =>
        watch(
            [part, query, reads],
            ([{ dataUrl }, asked], _, onCleanup) => {
                if (!dataUrl) return;
                state.value = { ...state.value, loading: true, failed: false };
                const controller = new AbortController();
                screenPartData(dataUrl, JSON.parse(asked) as Record<string, unknown>, controller.signal).then(
                    (data) => (state.value = { data, loading: false, failed: false }),
                    () => {
                        if (!controller.signal.aborted) {
                            state.value = { ...state.value, loading: false, failed: true };
                        }
                    },
                );
                onCleanup(() => controller.abort());
            },
            { immediate: true },
        ),
    );
    return { state, retry: () => void (reads.value += 1) };
}
