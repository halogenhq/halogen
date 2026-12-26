import { builtinName, resetFailedParts, type Action, type Resource } from '@halogenhq/core';
import { computed, h, shallowRef, toValue, type FunctionalComponent, type MaybeRefOrGetter } from 'vue';
import type { RunnerState } from '@/components/actions/action-runner';
import { usePanel } from '@/lib/panel-context';
import ResourceDialogs from './resource-dialogs.vue';

// Every matching record without `keys`.
export type ExportSelection = { action: Action; keys?: string[]; except?: string[]; count?: number };

export type ResourceActionRunner = {
    run: (action: Action, trigger: HTMLElement | null) => void;
    isRunning: (action: Action) => boolean;
    exportSelection: (selection: ExportSelection) => void;
    // The import's and the export's dialogs, which the page draws once.
    dialog: FunctionalComponent;
};

// The export is a write, so that no cross-site page can start one: the server sends the browser to a one-time link that
// downloads the file and leaves the page as it is, or back with a toast when the export is queued or refused. It holds
// what the list shows, so it starts at the list's own address. A relation manager's export and import run under its own
// `url`.
export function useResourceActions(
    resource: MaybeRefOrGetter<Resource>,
    runner: MaybeRefOrGetter<RunnerState>,
    url?: MaybeRefOrGetter<string | undefined>,
): ResourceActionRunner {
    const panel = usePanel();
    const base = computed(() => toValue(url) ?? `${panel.value.path}/${toValue(resource).slug}`);
    // The import's action and whether its dialog is open, or `undefined` until it first opens.
    const importing = shallowRef<{ action: Action; open: boolean }>();
    // The records of the export's open dialog, or `undefined` while it's closed.
    const exporting = shallowRef<ExportSelection>();
    // Each opening draws its dialog anew, so that one whose code didn't load tries again.
    const opening = shallowRef(0);
    const opens = (next: { importing?: Action; exporting?: ExportSelection }) => {
        resetFailedParts();
        opening.value++;
        importing.value = next.importing && { action: next.importing, open: true };
        exporting.value = next.exporting;
    };
    const exportSelection = (selection: ExportSelection) => opens({ exporting: selection });
    const actionUrl = (action: Action) => `${base.value}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        switch (builtinName(action)) {
            case 'export':
                exportSelection({ action });
                return;
            case 'import':
                opens({ importing: action });
                return;
            default:
                toValue(runner).run(action, actionUrl(action), trigger);
        }
    };
    const dialog: FunctionalComponent = () =>
        h(ResourceDialogs, {
            key: opening.value,
            resource: toValue(resource),
            base: base.value,
            url: toValue(url),
            importing: importing.value,
            exporting: exporting.value,
            onImport: (open: boolean) => (importing.value = importing.value && { ...importing.value, open }),
            onExported: () => (exporting.value = undefined),
        });
    return {
        run,
        isRunning: (action) => toValue(runner).running === actionUrl(action),
        exportSelection,
        dialog,
    };
}
