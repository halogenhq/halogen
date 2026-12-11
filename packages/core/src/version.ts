import type { LucideVersion, Version } from './contract.gen';

/** The schema version that this release reads, the contract's `v`. */
export const VERSION: Version = 1;

/** The release of lucide whose icons the contract names, which every renderer draws from. */
export const LUCIDE_VERSION: LucideVersion = '1.85.0';
