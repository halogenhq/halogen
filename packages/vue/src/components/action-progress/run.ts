import type { QueuedRun } from '@halogenhq/core';

export const PROP = 'queuedRuns';

export const isGoing = (run: QueuedRun) => !run.isFinished && !run.isCancelled;
