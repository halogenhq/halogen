import { createContext } from 'react';
import type { FooterSummaries } from '@/components/table/data-table-summary';

// What a list's page loads after its rows, each in a context of its own, so that it renders what shows it and not the
// list.
export const TabCountsContext = createContext<Record<string, number> | null | undefined>(undefined);
export const SummariesContext = createContext<FooterSummaries | null | undefined>(undefined);
