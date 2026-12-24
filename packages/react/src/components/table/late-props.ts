import { createContext } from 'react';
import type { Slot } from '@/hooks/use-slot';
import type { FooterSummaries } from '@/components/table/data-table-summary';

// What a list's page loads after its rows, each in a context of its own, so that it renders what shows it and not the
// list.
export const TabCountsContext = createContext<Record<string, number> | null | undefined>(undefined);
// Where the page shows the tabs' counts, beside the list's chart, while it does.
export const CountsSlotContext = createContext<Slot | null>(null);
export const SummariesContext = createContext<FooterSummaries | null | undefined>(undefined);
