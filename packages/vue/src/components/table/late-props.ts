import type { InjectionKey, ShallowRef } from 'vue';
import type { FooterSummaries } from '@/components/table/data-table-summary/summaries';

// What a list's page loads after its rows, each provided on its own, so that it draws what shows it and not the list.
export const TAB_COUNTS: InjectionKey<() => Record<string, number> | null | undefined> = Symbol('tab-counts');
// Where the page shows the tabs' counts, beside the list's chart, while it does.
export const COUNTS_PLACE: InjectionKey<ShallowRef<HTMLElement | null>> = Symbol('counts-place');
export const SUMMARIES: InjectionKey<() => FooterSummaries | null | undefined> = Symbol('summaries');
