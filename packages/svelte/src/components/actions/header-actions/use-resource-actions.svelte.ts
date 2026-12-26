import { builtinName, resetFailedParts, type Action, type Resource } from '@halogenhq/core';
import type { RunnerState } from '@/components/actions/action-runner';
import { usePanel } from '@/lib/panel-context.svelte';

// Every matching record without `keys`.
type ExportSelection = { action: Action; keys?: string[]; except?: string[]; count?: number };

export type ResourceActionRunner = {
    run: (action: Action, trigger: HTMLElement | null) => void;
    isRunning: (action: Action) => boolean;
    exportSelection: (selection: ExportSelection) => void;
    // What the import's and the export's dialogs show, which the page draws once with `ResourceDialogs`.
    readonly resource: Resource;
    readonly base: string;
    // A relation manager's own.
    readonly url: string | undefined;
    // Which opening of either dialog it is.
    readonly opening: number;
    // The import's action and whether its dialog is open, or `undefined` until it first opens.
    importing: { action: Action; open: boolean } | undefined;
    // The records of the export's open dialog, or `undefined` while it's closed.
    exporting: ExportSelection | undefined;
};

// The export is a write, so that no cross-site page can start one: the server sends the browser to a one-time link that
// downloads the file and leaves the page as it is, or back with a toast when the export is queued or refused. It holds
// what the list shows, so it starts at the list's own address. A relation manager's export and import run under its own
// `url`.
export function useResourceActions(
    options: () => { resource: Resource; runner: RunnerState; url?: string },
): ResourceActionRunner {
    const panel = usePanel();
    const base = $derived(options().url ?? `${panel.current.path}/${options().resource.slug}`);
    let importing = $state.raw<ResourceActionRunner['importing']>();
    let exporting = $state.raw<ExportSelection>();
    // Each opening draws its dialog anew, so that one whose code didn't load tries again.
    let opening = $state(0);
    const opens = (next: { importing?: Action; exporting?: ExportSelection }) => {
        resetFailedParts();
        opening++;
        importing = next.importing && { action: next.importing, open: true };
        exporting = next.exporting;
    };
    const exportSelection = (selection: ExportSelection) => opens({ exporting: selection });
    const actionUrl = (action: Action) => `${base}/actions/${encodeURIComponent(action.name)}`;
    return {
        run: (action, trigger) => {
            switch (builtinName(action)) {
                case 'export':
                    exportSelection({ action });
                    return;
                case 'import':
                    opens({ importing: action });
                    return;
                default:
                    options().runner.run(action, actionUrl(action), trigger);
            }
        },
        isRunning: (action) => options().runner.running === actionUrl(action),
        exportSelection,
        get resource() {
            return options().resource;
        },
        get base() {
            return base;
        },
        get url() {
            return options().url;
        },
        get opening() {
            return opening;
        },
        get importing() {
            return importing;
        },
        set importing(next) {
            importing = next;
        },
        get exporting() {
            return exporting;
        },
        set exporting(next) {
            exporting = next;
        },
    };
}
