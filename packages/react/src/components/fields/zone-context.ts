import { createContext } from 'react';

// The zone that a grid says once for its date and time inputs, under the ID that describes them.
export const ZoneContext = createContext<{ id: string; timezone: string | null } | null>(null);
